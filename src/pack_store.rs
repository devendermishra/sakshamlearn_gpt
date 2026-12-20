use crate::{saksham::*, state::State};
use serde::{Deserialize,Serialize};
use std::{collections::{BTreeMap,BTreeSet}, path::{Path,PathBuf}, sync::{Arc,OnceLock}};

#[cfg(not(target_os="android"))]
pub fn bundled()->Pack {
    let pictures:Vec<_>=crate::pictures::DEFAULT_CARDS.iter().cloned().map(|mut c|{c.asset=format!("assets/pictures/{}.jpg",c.id);c}).collect();
    let basic:Vec<_>=crate::basic::DEFAULT_SHEETS.iter().cloned().map(|mut s|{
        s.id=format!("basic-{}-{}",s.page,s.row);s.crop=crate::basic::pattern_crop(s.page);
        s.reference=format!("assets/practice/pencil-{}.jpg",s.page);s.file=format!("assets/practice/{}",s.file);s
    }).collect();
    let card=|c:&crate::literacy::content::Card|ReadingCard{id:c.id.into(),revision:0,grade:c.grade,skill:c.skill.map(str::to_owned),text:c.text.map(str::to_owned)};
    let aba_plans:Vec<_>=crate::aba::home_plans::PLANS.iter().map(|p|AbaPlan{title:p.title.into(),hindi_title:p.hindi_title.into(),activities:p.activities.iter().map(|a|AbaActivity{id:a.id.into(),revision:0,title:a.title.into(),prompt:a.prompt.into(),hindi_title:a.hindi_title.into(),hindi_prompt:a.hindi_prompt.into()}).collect()}).collect();
    let mut aba_practice:BTreeMap<_,_>=aba_plans.iter().flat_map(|p|p.activities.iter()).map(|a|(a.id.clone(),AbaPractice{revision:0,
        cards:crate::aba::practice::default_cards(&a.id).iter().map(|id|(*id).into()).collect(),
        modes:(0..3).map(|n|crate::aba::practice::default_mode(&a.id,n)).collect(),
        cues:[crate::aba::practice::default_cue(&a.id,crate::language::Language::Hindi,&a.hindi_prompt),crate::aba::practice::default_cue(&a.id,crate::language::Language::English,&a.prompt)]
    })).collect();
    aba_practice.insert("speech".into(),AbaPractice{revision:0,cards:pictures.iter().filter(|c|!c.sound.is_empty()).map(|c|c.id.clone()).collect(),modes:vec![crate::aba::practice::Mode::Adult],cues:["बड़े के साथ शब्द बोलें।".into(),"Practise the words with an adult.".into()]});
    let subjects=crate::content::BUNDLED.clone();
    let competencies=subjects.iter().flat_map(|s|s.topics.iter().map(move|t|format!("{}/{}",s.id,t.id))).collect();
    Pack {manifest:Manifest{format_version:FORMAT_VERSION,id:"saksham-default".into(),title:"Saksham default · Classes 1 and 2".into(),revision:1,classes:vec![1,2],modules:Modules{basic:true,aba:true},capabilities:vec!["classroom-v1".into(),"aba-v1".into()]},
        curriculum:Curriculum{subjects:Arc::new(subjects),english_math:crate::content::bundled_english_math(),competencies,..Default::default()},
        materials:Materials{tracing:crate::tracing_practice::bundled_models(),hindi_letters:crate::tracing_practice::default_hindi_letters(),hindi_consonants:crate::tracing_practice::default_hindi_consonants(),worksheets:Arc::new(crate::worksheets::DEFAULT_SHEETS.clone()),basic:Arc::new(basic),
            reading:Arc::new(crate::literacy::content::READING.iter().map(card).collect()),paragraphs:Arc::new(crate::literacy::content::PARAGRAPHS.iter().map(card).collect()),pictures:Arc::new(pictures),aba_plans:Arc::new(aba_plans),aba_practice},
        plans:crate::daily_exercises::bundled_plans(),assets:Arc::new(crate::pictures::bundled_assets())}
}
#[cfg(not(target_os="android"))]
pub fn class2(aba:bool,ruled:bool)->Pack {
    let mut p=bundled();p.manifest.id=if aba{"class-2"}else{"class-2-without-aba"}.into();
    if ruled{p.manifest.id.push_str("-ruled");}
    p.manifest.title=format!("Class 2 · English, Hindi, Mathematics and Basic · {} ABA Learning{}",if aba{"with"}else{"without"},if ruled{" · standard ruled paper"}else{""});p.manifest.classes=vec![2];p.manifest.modules.aba=aba;
    p.curriculum.subjects=Arc::new(p.curriculum.subjects.iter().cloned().map(|mut s|{s.topics.retain(|t|t.grade==2);s}).collect());
    p.curriculum.english_math.retain(|t|t.grade==2);
    p.materials.worksheets=Arc::new(p.materials.worksheets.iter().filter(|s|s.grade==2).cloned().collect());
    p.materials.reading=Arc::new(p.materials.reading.iter().filter(|s|s.grade==2).cloned().collect());
    p.materials.paragraphs=Arc::new(p.materials.paragraphs.iter().filter(|s|s.grade==2).cloned().collect());
    p.materials.tracing.retain(|key,_|key.split('/').nth(1)==Some("2"));
    p.plans.retain(|id,_|*id==crate::daily_exercises::PlanId::Class2);
    if !aba{p.materials.aba_plans=Arc::new(vec![]);p.materials.aba_practice.clear();p.materials.pictures=Arc::new(p.materials.pictures.iter().filter(|c|!c.id.starts_with("speech-")).cloned().collect());p.manifest.capabilities.retain(|s|s!="aba-v1");}
    if ruled{p.manifest.capabilities.push("ruled-paper-v1".into());for subject in ["en","math"]{p.curriculum.paper_defaults.insert(format!("2/{subject}"),PaperSpec{style:crate::content::Paper::Ruled,line_mm:8.0,margin_mm:12.0});}}
    let used:BTreeSet<_>=p.materials.pictures.iter().map(|c|c.asset.clone()).chain(p.materials.basic.iter().flat_map(|s|[s.file.clone(),s.reference.clone()])).collect();
    p.assets=Arc::new(p.assets.iter().filter(|(name,_)|used.contains(*name)).map(|(n,b)|(n.clone(),b.clone())).collect());p
}

#[derive(Clone,Serialize,Deserialize,PartialEq,Eq,Debug)]
pub struct Selection {pub id:String,pub revision:u32,pub title:String}
impl From<&Pack> for Selection {fn from(p:&Pack)->Self{Self{id:p.manifest.id.clone(),revision:p.manifest.revision,title:p.manifest.title.clone()}}}
#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct Registry {pub active:Option<Selection>,pub installed:Vec<Selection>}
fn registry_path(root:&Path)->PathBuf{root.join("saksham-files.json")}
pub fn registry(root:&Path)->Result<Registry>{crate::state::load_local(&registry_path(root)).map_err(|e|format!("Learning file registry: {e}"))}
pub fn file_path(root:&Path,s:&Selection)->PathBuf{root.join("curricula").join(&s.id).join(s.revision.to_string()).join("content.saksham")}
pub fn work_directory(root:&Path,s:&Selection)->PathBuf{
    if s.id=="saksham-default"&&s.revision==1{root.join("learner-work")}else{root.join("learner-work").join("packs").join(&s.id).join(s.revision.to_string())}
}
fn validate_selection(s:&Selection)->Result<()> {if s.id.is_empty()||s.id.len()>96||!s.id.bytes().all(|c|c.is_ascii_alphanumeric()||b"-_".contains(&c))||s.revision==0{Err("Invalid stored learning file identity.".into())}else{Ok(())}}
fn copy_work(from:&Path,to:&Path)->Result<()> {
    if !from.exists(){return Ok(());}std::fs::create_dir_all(to).map_err(|e|e.to_string())?;
    for item in std::fs::read_dir(from).map_err(|e|e.to_string())? {
        let item=item.map_err(|e|e.to_string())?;let ty=item.file_type().map_err(|e|e.to_string())?;
        if ty.is_symlink(){return Err("Learner storage contains an unsupported link.".into());}
        let target=to.join(item.file_name());if ty.is_dir(){if item.file_name()!="packs"{copy_work(&item.path(),&target)?;}}else if item.file_name()!="aba-observations.json"&&!target.exists(){std::fs::copy(item.path(),target).map_err(|e|e.to_string())?;}
    }Ok(())
}
pub fn install(root:&Path,bytes:&[u8])->Result<Selection>{
    let p=Pack::decode(bytes)?;let selected=Selection::from(&p);let mut list=registry(root)?;
    for s in &list.installed{validate_selection(s)?;}
    let canonical=p.encode()?;let destination=file_path(root,&selected);
    if destination.exists(){if std::fs::read(&destination).map_err(|e|e.to_string())?!=canonical{return Err("Different content uses this file ID and revision. Increase its revision before importing.".into());}if !list.installed.contains(&selected){list.installed.push(selected.clone());crate::state::save_local(&registry_path(root),&list).map_err(|e|e.to_string())?;}return Ok(selected);}
    if let Some(previous)=list.installed.iter().filter(|s|s.id==selected.id).max_by_key(|s|s.revision){
        if previous.revision>=selected.revision{return Err("Use a newer revision for this learning file.".into());}
        let old=Pack::decode(&std::fs::read(file_path(root,previous)).map_err(|e|e.to_string())?)?;
        check_revisions(&old,&p)?;
        copy_work(&work_directory(root,previous),&work_directory(root,&selected))?;
        if previous.id=="saksham-default"&&previous.revision==1&&root.join("progress.json").exists(){let path=work_directory(root,&selected).join("progress.json");if !path.exists(){std::fs::copy(root.join("progress.json"),path).map_err(|e|e.to_string())?;}}
    }
    std::fs::create_dir_all(destination.parent().unwrap()).map_err(|e|e.to_string())?;
    let mut stage=tempfile::NamedTempFile::new_in(destination.parent().unwrap()).map_err(|e|e.to_string())?;
    use std::io::Write;stage.write_all(&canonical).map_err(|e|e.to_string())?;stage.as_file().sync_all().map_err(|e|e.to_string())?;
    stage.persist_noclobber(&destination).map_err(|e|e.to_string())?;
    list.installed.push(selected.clone());crate::state::save_local(&registry_path(root),&list).map_err(|e|e.to_string())?;Ok(selected)
}
fn check_revisions(old:&Pack,new:&Pack)->Result<()> {
    for s in new.curriculum.subjects.iter(){for t in &s.topics{
        if let Some(previous)=old.curriculum.subjects.iter().find(|o|o.id==s.id).and_then(|o|o.topics.iter().find(|o|o.id==t.id)){
            if (t.exercises!=previous.exercises||t.recall!=previous.recall||t.grade!=previous.grade)&&t.revision<=previous.revision{return Err(format!("Increase the activity revision for {} before changing its work.",t.title));}
        }
    }}
    for s in new.materials.worksheets.iter(){if let Some(old)=old.materials.worksheets.iter().find(|o|o.id==s.id){if serde_json::to_value(&s.tasks).unwrap()!=serde_json::to_value(&old.tasks).unwrap()&&s.revision<=old.revision{return Err(format!("Increase the worksheet revision: {}",s.title));}}}
    for s in new.materials.basic.iter(){if let Some(previous)=old.materials.basic.iter().find(|o|o.id==s.id){if (s.file!=previous.file||new.assets.get(&s.file)!=old.assets.get(&previous.file)||s.crop!=previous.crop)&&s.revision<=previous.revision{return Err(format!("Increase the Basic activity revision: {}",s.id));}}}
    for (previous,next) in [(&old.materials.reading,&new.materials.reading),(&old.materials.paragraphs,&new.materials.paragraphs)]{for c in next.iter(){if let Some(p)=previous.iter().find(|p|p.id==c.id){if (c.text!=p.text||c.grade!=p.grade)&&c.revision<=p.revision{return Err(format!("Increase the reading/paragraph revision: {}",c.id));}}}}
    for (id,c) in &new.materials.aba_practice{if let Some(p)=old.materials.aba_practice.get(id){if (c.cards!=p.cards||c.modes!=p.modes||c.cues!=p.cues)&&c.revision<=p.revision{return Err(format!("Increase the ABA practice revision: {id}"));}}}
    for c in new.materials.aba_plans.iter().flat_map(|p|&p.activities){if let Some(p)=old.materials.aba_plans.iter().flat_map(|p|&p.activities).find(|p|p.id==c.id){if (c.prompt!=p.prompt||c.hindi_prompt!=p.hindi_prompt)&&c.revision<=p.revision{return Err(format!("Increase the ABA checklist activity revision: {}",c.id));}}}
    for (key,models) in &new.materials.tracing{if let Some(previous)=old.materials.tracing.get(key){for c in models{if previous.iter().any(|p|p.id==c.id&&p.text!=c.text){return Err(format!("Use a new tracing model ID after changing its text: {}",c.id));}}}}
    let previous:BTreeMap<_,_>=old.plans.values().flat_map(|p|&p.days).flat_map(|d|&d.tasks).map(|t|(&t.id,t)).collect();
    for task in new.plans.values().flat_map(|p|&p.days).flat_map(|d|&d.tasks){if let Some(before)=previous.get(&task.id){if task_content(old,before)!=task_content(new,task){return Err(format!("Daily task {} changed its source. Give the changed task a new occurrence ID.",task.id));}}}
    Ok(())
}
fn task_content(pack:&Pack,task:&crate::daily_exercises::Task)->Vec<u8>{
    use crate::daily_exercises::Source;
    let content=match &task.source{
        Source::Lesson{topic,index,recall}=>{let t=pack.curriculum.subjects.iter().find(|s|s.id==task.subject).unwrap().topics.iter().find(|t|t.id==*topic).unwrap();serde_json::json!([task.subject,t.id,t.revision,t.grade,if *recall{serde_json::to_value(&t.recall[*index]).unwrap()}else{serde_json::to_value(&t.exercises[*index]).unwrap()}])},
        Source::Worksheet{sheet,index}=>{let s=pack.materials.worksheets.iter().find(|s|s.id==*sheet).unwrap();serde_json::json!([s.subject,s.id,s.revision,s.grade,s.tasks[*index]])},
        Source::Basic{index}=>{let s=&pack.materials.basic[*index];serde_json::json!([s.id,s.revision,s.file,s.crop])}
    };serde_json::to_vec(&content).unwrap()
}
pub fn select(root:&Path,selection:Option<Selection>)->Result<()> {
    let mut list=registry(root)?;
    if let Some(s)=&selection{validate_selection(s)?;if !list.installed.contains(s){return Err("This learning file has not been imported.".into());}Pack::decode(&std::fs::read(file_path(root,s)).map_err(|e|e.to_string())?)?;}
    list.active=selection;crate::state::save_local(&registry_path(root),&list).map_err(|e|e.to_string())
}
pub fn recover_default(root:&Path)->Result<()> {
    if registry(root).is_err(){let path=registry_path(root);if path.exists(){let backup=root.join(format!("saksham-files-preserved-{}.json",crate::content::new_id()));std::fs::rename(&path,backup).map_err(|e|e.to_string())?;}crate::state::save_local(&path,&Registry::default()).map_err(|e|e.to_string())?;Ok(())}else{select(root,None)}
}

#[cfg(not(target_os="android"))]
fn write_atomic(path:&Path,bytes:&[u8])->Result<()>{
    use std::io::Write;
    let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or_else(||Path::new("."));std::fs::create_dir_all(parent).map_err(|e|e.to_string())?;
    let mut temporary=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?;temporary.write_all(bytes).map_err(|e|e.to_string())?;temporary.as_file().sync_all().map_err(|e|e.to_string())?;temporary.persist(path).map_err(|e|e.to_string())?;Ok(())
}
#[cfg(not(target_os="android"))]
fn review(pack:&Pack)->String{
    let mut out=format!("# {}\n\nFile ID: `{}` · Revision {}\n\nReview content, answer keys, daily coverage and paper settings before distribution.\n\n",pack.manifest.title,pack.manifest.id,pack.manifest.revision);
    for subject in pack.curriculum.subjects.iter(){out+=&format!("## {}\n\n",subject.name);for topic in &subject.topics{out+=&format!("### Class {} · {}\n\nActivity ID: `{}` · revision {}\n\n",topic.grade,topic.title,topic.id,topic.revision);for exercise in &topic.exercises{out+=&format!("#### {}\n\n```json\n{}\n```\n\n",exercise.id,serde_json::to_string_pretty(&exercise.kind).unwrap());}out+=&format!("Recall and answer keys:\n\n```json\n{}\n```\n\n",serde_json::to_string_pretty(&topic.recall).unwrap());}}
    out+="## Materials\n\n";for sheet in pack.materials.worksheets.iter(){out+=&format!("### {} · Class {}\n\n```json\n{}\n```\n\n",sheet.title,sheet.grade,serde_json::to_string_pretty(sheet).unwrap());}
    for card in pack.materials.reading.iter().chain(pack.materials.paragraphs.iter()){out+=&format!("### {} / {}\n\n{}\n\n{}\n\n",card.skill[0],card.skill[1],card.text[0],card.text[1]);}
    out+="## Paper settings\n\n```json\n";out+=&serde_json::to_string_pretty(&pack.curriculum.paper_defaults).unwrap();out+="\n```\n\n## Prepared daily sequence\n\n";
    for plan in pack.plans.values(){for day in &plan.days{out+=&format!("### Day {} · {} tasks\n\n",day.number,day.tasks.len());for task in &day.tasks{out+=&format!("- {}: {} (`{}`)\n",task.subject,task.goal,task.id);}out+="\n";}}out
}

#[derive(Clone,Default,Serialize,Deserialize)]
struct Preferences {pin:Option<crate::state::Pin>,scale:Option<f64>,vertical_scale:Option<f64>,appearance:crate::appearance::Appearance,math_language:crate::language::Language,aba_language:Option<crate::language::Language>,daily_minutes:u16}
impl Preferences {
    fn from(s:&State)->Self{Self{pin:s.pin.clone(),scale:s.scale,vertical_scale:s.vertical_scale,appearance:s.appearance,math_language:s.math_language,aba_language:s.aba_language,daily_minutes:s.daily_minutes}}
    fn apply(&self,s:&mut State){s.pin=self.pin.clone();s.scale=self.scale;s.vertical_scale=self.vertical_scale;s.appearance=self.appearance;s.math_language=self.math_language;s.aba_language=self.aba_language;s.daily_minutes=self.daily_minutes;}
}
static ROOT:OnceLock<PathBuf>=OnceLock::new();
pub fn save_preferences(s:&State)->std::io::Result<()> {
    static LAST:std::sync::Mutex<Vec<u8>>=std::sync::Mutex::new(Vec::new());
    if let Some(root)=ROOT.get(){let preferences=Preferences::from(s);let bytes=serde_json::to_vec(&preferences)?;let mut last=LAST.lock().unwrap();if *last!=bytes{crate::state::save_local(&root.join("device-preferences.json"),&preferences)?;*last=bytes;}}Ok(())
}
#[derive(Clone)]
pub struct Workspace {pub root:PathBuf,pub path:PathBuf,pub work:PathBuf,pub state:State}
pub fn open()->Result<Workspace>{
    let legacy=crate::platform::state_path().map_err(|e|e.to_string())?;let root=legacy.parent().ok_or("No storage directory.")?.to_owned();
    let list=registry(&root)?;
    let pack=if let Some(s)=&list.active {validate_selection(s)?;Arc::new(Pack::decode(&std::fs::read(file_path(&root,s)).map_err(|e|format!("Learning file unavailable: {e}. Restore it or choose the default file."))?)?)}else{crate::saksham::default_pack()};
    pack.validate()?;crate::saksham::activate(pack.clone());
    let selected=Selection::from(pack.as_ref());let work=work_directory(&root,&selected);
    let path=if selected.id=="saksham-default"&&selected.revision==1 {legacy.clone()}else{work.join("progress.json")};
    let mut state=crate::state::load(&path).map_err(|e|e.to_string())?;
    let prefs_path=root.join("device-preferences.json");
    if prefs_path.exists(){let p:Preferences=crate::state::load_local(&prefs_path).map_err(|e|e.to_string())?;p.apply(&mut state);}
    else{let legacy_state=crate::state::load(&legacy).map_err(|e|e.to_string())?;let p=Preferences::from(&legacy_state);p.apply(&mut state);crate::state::save_local(&prefs_path,&p).map_err(|e|e.to_string())?;}
    state.catalog.base=Some(pack.curriculum.subjects.clone());let _=ROOT.set(root.clone());
    Ok(Workspace{root,path,work,state})
}

#[cfg(not(target_os="android"))]
pub fn command_line()->Option<Result<()>> {
    let args:Vec<_>=std::env::args().skip(1).collect();let command=args.first()?.as_str();
    if !["--export-default","--export-class2","--export-source","--build-saksham","--check-saksham"].contains(&command){return None;}
    Some((||{
        let file=args.get(1).ok_or("Supply an output file or source directory.")?;
        let p=match command {
            "--export-default"=>bundled(),
            "--export-class2"|"--export-source"=>class2(!args.iter().any(|a|a=="--without-aba"),args.iter().any(|a|a=="--ruled")),
            "--check-saksham"=>Pack::decode(&std::fs::read(file).map_err(|e|e.to_string())?)?,
            "--build-saksham"=>{
                let root=Path::new(file);let mut entries=BTreeMap::new();
                fn collect(root:&Path,dir:&Path,entries:&mut BTreeMap<String,Vec<u8>>)->Result<()>{for entry in std::fs::read_dir(dir).map_err(|e|e.to_string())?{let e=entry.map_err(|e|e.to_string())?;let ty=e.file_type().map_err(|e|e.to_string())?;if ty.is_symlink(){return Err("Source links are not supported.".into());}if ty.is_dir(){collect(root,&e.path(),entries)?;}else{let name=e.path().strip_prefix(root).unwrap().to_string_lossy().replace('\\',"/");entries.insert(name,std::fs::read(e.path()).map_err(|e|e.to_string())?);}}Ok(())}
                collect(root,root,&mut entries)?;Pack::decode(&crate::pack_archive::write(&entries)?)?
            },_=>unreachable!()
        };
        p.validate()?;let bytes=p.encode()?;
        if command=="--export-source"{
            let root=Path::new(file);if root.exists(){return Err("Choose a new source directory to avoid replacing your edits.".into());}
            for (name,data) in crate::pack_archive::read(&bytes)? {let path=root.join(name);std::fs::create_dir_all(path.parent().unwrap()).map_err(|e|e.to_string())?;std::fs::write(path,data).map_err(|e|e.to_string())?;}
        }else if command!="--check-saksham"{let output=if command=="--build-saksham"{args.get(2).ok_or("Supply the output .saksham file.")?}else{file};write_atomic(Path::new(output),&bytes)?;}
        let mut report=p.report();report["archive_bytes"]=bytes.len().into();let report=serde_json::to_string_pretty(&report).unwrap();
        if command!="--check-saksham"{let output=if command=="--build-saksham"{&args[2]}else{file};write_atomic(Path::new(&format!("{output}.report.json")),report.as_bytes())?;write_atomic(Path::new(&format!("{output}.review.md")),review(&p).as_bytes())?;}
        println!("{report}");Ok(())
    })())
}
#[cfg(target_os="android")]
pub fn command_line()->Option<Result<()>>{None}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn invalid_import_and_duplicate_recovery_preserve_student_files(){
        let dir=tempfile::tempdir().unwrap();let root=dir.path();std::fs::create_dir_all(root.join("learner-work")).unwrap();let observations=root.join("learner-work/aba-observations.json");std::fs::write(&observations,b"private events").unwrap();
        assert!(install(root,b"broken file").is_err());assert!(!registry_path(root).exists());
        let p=crate::saksham::tiny_pack();let bytes=p.encode().unwrap();let s=install(root,&bytes).unwrap();assert!(registry(root).unwrap().active.is_none());assert_eq!(registry(root).unwrap().installed.len(),1);
        // Recover an interrupted registration without creating a second curriculum.
        crate::state::save_local(&registry_path(root),&Registry::default()).unwrap();assert_eq!(install(root,&bytes).unwrap(),s);assert_eq!(registry(root).unwrap().installed.len(),1);
        install(root,&bytes).unwrap();assert_eq!(registry(root).unwrap().installed.len(),1);select(root,Some(s)).unwrap();select(root,None).unwrap();assert_eq!(std::fs::read(observations).unwrap(),b"private events");
    }
    #[test]fn updates_preserve_work_and_require_changed_activity_revisions(){
        let dir=tempfile::tempdir().unwrap();let root=dir.path();let mut p=crate::saksham::tiny_pack();let first=install(root,&p.encode().unwrap()).unwrap();let work=work_directory(root,&first);std::fs::create_dir_all(&work).unwrap();std::fs::write(work.join("old-ink.json"),b"old ink").unwrap();
        p.manifest.revision=2;Arc::make_mut(&mut p.curriculum.subjects)[0].topics[0].exercises[0].id.push_str("-changed");assert!(install(root,&p.encode().unwrap()).is_err());
        Arc::make_mut(&mut p.curriculum.subjects)[0].topics[0].revision+=1;assert!(install(root,&p.encode().unwrap()).is_err());Arc::make_mut(p.plans.get_mut(&crate::daily_exercises::PlanId::File).unwrap()).days[0].tasks[0].id.push_str("-v2");let second=install(root,&p.encode().unwrap()).unwrap();assert_eq!(std::fs::read(work_directory(root,&second).join("old-ink.json")).unwrap(),b"old ink");assert!(work.join("old-ink.json").exists());
        let mut conflicting=p.clone();conflicting.manifest.title.push_str(" conflict");assert!(install(root,&conflicting.encode().unwrap()).is_err());
    }
}
