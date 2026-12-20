//! Shared, versioned curriculum contract. Learner records never belong to this model.
use crate::{content::{Paper, Subject, Topic}, daily_exercises::{Manifest as DailyPlan, PlanId}};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap,BTreeSet}, sync::{Arc,LazyLock,RwLock}};

pub type Result<T> = std::result::Result<T,String>;
pub const FORMAT_VERSION: u32 = 1;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format_version:u32, pub id:String, pub title:String, pub revision:u32,
    pub classes:Vec<u8>, pub modules:Modules,
    #[serde(default)] pub capabilities:Vec<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Modules { pub basic:bool, pub aba:bool }
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PaperSpec {
    pub style:Paper,
    #[serde(default="line_spacing")] pub line_mm:f64,
    #[serde(default)] pub margin_mm:f64,
}
fn line_spacing()->f64 {8.0}
impl PaperSpec { pub fn legacy(style:Paper)->Self {Self{style,line_mm:8.0,margin_mm:0.0}} }
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Curriculum {
    pub subjects:Arc<Vec<Subject>>,
    #[serde(default)] pub english_math:Vec<Topic>,
    #[serde(default)] pub paper_defaults:BTreeMap<String,PaperSpec>,
    #[serde(default)] pub paper_overrides:BTreeMap<String,PaperSpec>,
    // Explicit compatibility mappings; arbitrary titles cannot create mastery evidence.
    #[serde(default)] pub competencies:BTreeSet<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadingCard {pub id:String,#[serde(default)]pub revision:u32,pub grade:u8,pub skill:[String;2],pub text:[String;2]}
impl ReadingCard{pub fn key(&self)->String{if self.revision==0{self.id.clone()}else{format!("{}@{}",self.id,self.revision)}}}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbaActivity {pub id:String,#[serde(default)]pub revision:u32,pub title:String,pub prompt:String,pub hindi_title:String,pub hindi_prompt:String}
impl AbaActivity{pub fn key(&self)->String{if self.revision==0{self.id.clone()}else{format!("{}@{}",self.id,self.revision)}}}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbaPlan {pub title:String,pub hindi_title:String,pub activities:Vec<AbaActivity>}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbaPractice {#[serde(default)]pub revision:u32,pub cards:Vec<String>,pub modes:Vec<crate::aba::practice::Mode>,pub cues:[String;2]}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Materials {
    #[serde(default)] pub tracing:BTreeMap<String,Vec<crate::tracing_practice::Model>>,
    #[serde(default)] pub hindi_letters:Vec<String>,
    #[serde(default)] pub hindi_consonants:Vec<String>,
    #[serde(default)] pub worksheets:Arc<Vec<crate::worksheets::Sheet>>,
    #[serde(default)] pub basic:Arc<Vec<crate::basic::Sheet>>,
    #[serde(default)] pub reading:Arc<Vec<ReadingCard>>,
    #[serde(default)] pub paragraphs:Arc<Vec<ReadingCard>>,
    #[serde(default)] pub pictures:Arc<Vec<crate::pictures::Card>>,
    #[serde(default)] pub aba_plans:Arc<Vec<AbaPlan>>,
    #[serde(default)] pub aba_practice:BTreeMap<String,AbaPractice>,
}
#[derive(Clone)]
pub struct Pack {
    pub manifest:Manifest,pub curriculum:Curriculum,pub materials:Materials,
    pub plans:BTreeMap<PlanId,Arc<DailyPlan>>,
    pub assets:Arc<BTreeMap<String,Vec<u8>>>,
}
fn json<T:serde::de::DeserializeOwned>(files:&BTreeMap<String,Vec<u8>>,name:&str)->Result<T> {
    serde_json::from_slice(files.get(name).ok_or_else(||format!("Missing {name}."))?)
        .map_err(|e|format!("{name}: {e}"))
}
fn identifier(id:&str)->bool { !id.is_empty() && id.len()<=96 && id.bytes().all(|c|c.is_ascii_alphanumeric()||b"-_".contains(&c)) }
fn file_id(id:&str)->bool{id.len()<=96&&!id.contains('/')&&crate::pack_archive::safe_path(id)}
fn unique<'a>(ids:impl Iterator<Item=&'a str>,label:&str)->Result<()> {
    let mut set=BTreeSet::new();for id in ids {if id.trim().is_empty()||!set.insert(id){return Err(format!("Empty or duplicate {label}: {id}"));}}Ok(())
}
impl Pack {
    pub fn decode(bytes:&[u8])->Result<Self> {
        let mut files=crate::pack_archive::read(bytes)?;
        let pack=Self {manifest:json(&files,"manifest.json")?,curriculum:json(&files,"curriculum.json")?,
            materials:json(&files,"materials.json")?,plans:json(&files,"plans.json")?,
            assets:Arc::new({for n in ["manifest.json","curriculum.json","materials.json","plans.json"] {files.remove(n);}files})};
        pack.validate()?;Ok(pack)
    }
    pub fn encode(&self)->Result<Vec<u8>> {
        self.validate()?;let mut files=(*self.assets).clone();
        for (name,bytes) in [("manifest.json",serde_json::to_vec(&self.manifest)),("curriculum.json",serde_json::to_vec(&self.curriculum)),
            ("materials.json",serde_json::to_vec(&self.materials)),("plans.json",serde_json::to_vec(&self.plans))] {
            files.insert(name.into(),bytes.map_err(|e|e.to_string())?);
        }crate::pack_archive::write(&files)
    }
    pub fn validate(&self)->Result<()> {
        let m=&self.manifest;
        if m.format_version!=FORMAT_VERSION {return Err(format!("Unsupported Saksham format {}. This app supports {FORMAT_VERSION}.",m.format_version));}
        if !identifier(&m.id)||m.title.trim().is_empty()||m.revision==0 {return Err("Enter a valid file ID, title, and positive revision.".into());}
        if m.classes.is_empty()||m.classes.iter().any(|n|!(1..=12).contains(n))||m.classes.iter().collect::<BTreeSet<_>>().len()!=m.classes.len(){return Err("Declare distinct classes from 1 to 12.".into());}
        for c in &m.capabilities {if !["classroom-v1","ruled-paper-v1","aba-v1"].contains(&c.as_str()){return Err(format!("This app does not support capability: {c}"));}}
        if self.curriculum.subjects.is_empty(){return Err("Include at least one academic subject.".into());}
        unique(self.curriculum.subjects.iter().map(|s|s.id.as_str()),"subject ID")?;
        let picture_ids:BTreeSet<_>=self.materials.pictures.iter().map(|c|c.id.as_str()).collect();
        unique(self.materials.pictures.iter().map(|c|c.id.as_str()),"picture ID")?;
        for s in self.curriculum.subjects.iter(){
            if !identifier(&s.id)||s.name.trim().is_empty(){return Err("Invalid subject.".into());}
            unique(s.topics.iter().map(|t|t.id.as_str()),"topic ID")?;
            for t in &s.topics {
                if !m.classes.contains(&t.grade){return Err(format!("{} uses an undeclared class.",t.title));}
                unique(t.exercises.iter().map(|e|e.id.as_str()),"exercise ID")?;
                let mut checked=t.clone();
                for e in &mut checked.exercises {if let Some(id)=e.picture.take(){if !picture_ids.contains(id.as_str()){return Err(format!("Missing picture {id}."));}}}
                checked.validate().map_err(|e|format!("{}: {e}",t.title))?;
            }
        }
        unique(self.curriculum.english_math.iter().map(|t|t.id.as_str()),"translated math topic ID")?;
        for translated in &self.curriculum.english_math{
            let base=self.curriculum.subjects.iter().find(|s|s.id=="math").and_then(|s|s.topics.iter().find(|t|t.id==translated.id)).ok_or("A math translation has no matching source topic.")?;
            if translated.revision!=base.revision||translated.grade!=base.grade||translated.exercises.len()!=base.exercises.len()||translated.recall.len()!=base.recall.len()||translated.exercises.iter().zip(&base.exercises).any(|(a,b)|a.id!=b.id||std::mem::discriminant(&a.kind)!=std::mem::discriminant(&b.kind)){return Err("Math translations must retain source identities, revisions and step structure.".into());}
            let mut checked=translated.clone();for e in &mut checked.exercises{if let Some(id)=e.picture.take(){if !picture_ids.contains(id.as_str()){return Err(format!("Missing translated picture: {id}"));}}}checked.validate()?;
        }
        for spec in self.curriculum.paper_defaults.values().chain(self.curriculum.paper_overrides.values()) {
            if !spec.line_mm.is_finite()||!(4.0..=20.0).contains(&spec.line_mm)||!spec.margin_mm.is_finite()||!(0.0..=30.0).contains(&spec.margin_mm){return Err("Paper spacing or margins are out of range.".into());}
        }
        let asset=|name:&str|->Result<()> {if !name.starts_with("assets/")||!self.assets.contains_key(name){Err(format!("Missing asset: {name}"))}else{Ok(())}};
        for (name,bytes) in self.assets.iter(){
            if !name.starts_with("assets/")||!crate::pack_archive::safe_path(name)||image_mime(bytes).is_none(){return Err(format!("Unsupported image asset: {name}"));}
            let (width,height)=image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|e|e.to_string())?.into_dimensions().map_err(|e|format!("Invalid image {name}: {e}"))?;
            if width==0||height==0||width>8192||height>8192||(width as u64)*(height as u64)>16_000_000{return Err(format!("Image dimensions exceed the tablet limit: {name}"));}
        }
        for c in self.materials.pictures.iter(){asset(&c.asset)?;}
        unique(self.materials.worksheets.iter().map(|s|s.id.as_str()),"worksheet ID")?;
        for s in self.materials.worksheets.iter(){
            if !file_id(&s.id){return Err("Invalid worksheet ID.".into());}
            if !m.classes.contains(&s.grade)||!self.curriculum.subjects.iter().any(|x|x.id==s.subject){return Err(format!("Worksheet {} has no matching class/subject.",s.id));}
            if s.tasks.is_empty(){return Err("A worksheet needs tasks.".into());}
            for t in &s.tasks {
                if let Some(id)=&t.picture {if !picture_ids.contains(id.as_str()){return Err(format!("Missing worksheet picture {id}."));}}
                use crate::worksheets::Action;
                match &t.action {
                    Action::Choice{options,correct} if options.len()<2||*correct>=options.len()||options.iter().collect::<BTreeSet<_>>().len()!=options.len()=>return Err("Invalid worksheet choices.".into()),
                    Action::Order{options,order} if order.len()!=options.len()||order.iter().copied().collect::<BTreeSet<_>>()!=(0..options.len()).collect()=>return Err("Invalid worksheet order.".into()),
                    Action::Number{answer} if answer.trim().is_empty()=>return Err("Missing worksheet answer.".into()),
                    _=>{}
                }
            }
        }
        unique(self.materials.basic.iter().map(|s|s.id.as_str()),"Basic activity ID")?;
        if m.modules.basic==self.materials.basic.is_empty(){return Err("Basic availability must match its activities.".into());}
        for s in self.materials.basic.iter(){asset(&s.file)?;asset(&s.reference)?;if let Some(c)=s.crop{if c.iter().any(|v|!v.is_finite()||!(0.0..=1.0).contains(v))||c[2]<=0.0||c[3]<=0.0||c[0]+c[2]>1.0||c[1]+c[3]>1.0{return Err("Invalid Basic crop.".into());}}}
        let referenced:BTreeSet<_>=self.materials.pictures.iter().map(|c|c.asset.as_str()).chain(self.materials.basic.iter().flat_map(|s|[s.file.as_str(),s.reference.as_str()])).collect();
        if self.assets.keys().any(|path|!referenced.contains(path.as_str())){return Err("Remove unreferenced assets before sharing this learning file.".into());}
        for list in [&self.materials.reading,&self.materials.paragraphs]{
            unique(list.iter().map(|c|c.id.as_str()),"reading card ID")?;
            if list.iter().any(|c|!file_id(&c.id)||!m.classes.contains(&c.grade)||c.skill.iter().chain(c.text.iter()).any(|s|s.trim().is_empty())){return Err("Invalid reading/paragraph card.".into());}
        }
        for (key,models) in &self.materials.tracing {
            let fields:Vec<_>=key.splitn(3,'/').collect();
            if fields.len()!=3||!self.curriculum.subjects.iter().any(|s|s.id==fields[0])||!fields[1].parse::<u8>().is_ok_and(|g|m.classes.contains(&g)){return Err(format!("Invalid tracing set: {key}"));}
            unique(models.iter().map(|x|x.id.as_str()),"tracing model ID")?;
            if models.iter().any(|m|!file_id(&m.id)||m.text.trim().is_empty()){return Err("A tracing model or its ID is invalid.".into());}
        }
        if !m.modules.aba&&(!self.materials.aba_plans.is_empty()||!self.materials.aba_practice.is_empty()){return Err("ABA materials require the ABA module.".into());}
        unique(self.materials.aba_plans.iter().flat_map(|p|p.activities.iter()).map(|a|a.id.as_str()),"ABA activity ID")?;
        for p in self.materials.aba_plans.iter(){for a in &p.activities {
            let config=self.materials.aba_practice.get(&a.id).ok_or_else(||format!("Missing ABA practice: {}",a.id))?;
            if config.cards.is_empty()||config.modes.is_empty()||config.cards.iter().any(|id|!picture_ids.contains(id.as_str())){return Err(format!("Invalid ABA pictures/modes: {}",a.id));}
            use crate::aba::practice::Mode;
            if config.cards.iter().collect::<BTreeSet<_>>().len()!=config.cards.len(){return Err("ABA picture groups must use distinct picture IDs.".into());}
            if config.modes.iter().any(|m|matches!(m,Mode::Identify|Mode::Match|Mode::Pattern|Mode::YesNo))&&config.cards.len()<2{return Err("Interactive ABA practice requires at least two target pictures.".into());}
            if config.modes.contains(&Mode::Sort)&&config.cards.iter().any(|id|!self.materials.pictures.iter().find(|p|p.id==*id).is_some_and(|p|matches!(p.category.as_str(),"bird"|"transport"))){return Err("Sorting practice supports bird and transport groups.".into());}
        }}
        if self.plans.is_empty(){return Err("Include a prepared daily sequence.".into());}
        for plan in self.plans.values(){
            if plan.days.is_empty(){return Err("A daily plan needs at least one day.".into());}
            unique(plan.days.iter().flat_map(|d|d.tasks.iter()).map(|t|t.id.as_str()),"daily task occurrence ID")?;
            for (i,day) in plan.days.iter().enumerate(){
                if day.number!=i+1{return Err("Daily sequence numbers must start at 1 without gaps.".into());}
                for task in &day.tasks {
                    use crate::daily_exercises::Source;
                    if !m.classes.contains(&task.grade){return Err("A daily task uses an undeclared class.".into());}
                    match &task.source {
                        Source::Lesson{topic,index,recall}=>{let t=self.curriculum.subjects.iter().find(|s|s.id==task.subject).and_then(|s|s.topics.iter().find(|t|t.id==*topic)).ok_or("Daily lesson reference is missing.")?;if *index>=if *recall{t.recall.len()}else{t.exercises.len()}{return Err("Daily lesson step is missing.".into());}},
                        Source::Worksheet{sheet,index}=>{let s=self.materials.worksheets.iter().find(|s|s.id==*sheet).ok_or("Daily worksheet is missing.")?;if *index>=s.tasks.len()||s.subject!=task.subject||s.grade!=task.grade{return Err("Daily worksheet step does not match.".into());}},
                        Source::Basic{index}=>{if task.subject!="basic"||!m.modules.basic||*index>=self.materials.basic.len(){return Err("Daily Basic reference is missing.".into());}}
                    }
                }
            }
        }
        Ok(())
    }
    pub fn paper(&self,subject:&str,grade:u8,key:&str,original:Paper)->PaperSpec {
        self.curriculum.paper_overrides.get(key).or_else(||self.curriculum.paper_defaults.get(&format!("{grade}/{subject}")))
            .or_else(||self.curriculum.paper_defaults.get(subject)).or_else(||self.curriculum.paper_defaults.get("*"))
            .copied().unwrap_or_else(||PaperSpec::legacy(original))
    }
    pub fn source(&self,path:&str)->String {
        use base64::Engine;
        self.assets.get(path).and_then(|bytes|image_mime(bytes).map(|mime|format!("data:{mime};base64,{}",base64::engine::general_purpose::STANDARD.encode(bytes)))).unwrap_or_default()
    }
    pub fn report(&self)->serde_json::Value {
        serde_json::json!({"id":self.manifest.id,"title":self.manifest.title,"revision":self.manifest.revision,"classes":self.manifest.classes,
            "subjects":self.curriculum.subjects.iter().map(|s|serde_json::json!({"id":s.id,"topics":s.topics.len(),"exercises":s.topics.iter().map(|t|t.exercises.len()).sum::<usize>()})).collect::<Vec<_>>(),
            "worksheets":self.materials.worksheets.len(),"basic":self.materials.basic.len(),"aba":self.manifest.modules.aba,
            "plans":self.plans.values().map(|p|serde_json::json!({"days":p.days.len(),"tasks":p.days.iter().map(|d|d.tasks.len()).sum::<usize>()})).collect::<Vec<_>>(),
            "assets":self.assets.len(),"expanded_asset_bytes":self.assets.values().map(Vec::len).sum::<usize>()})
    }
}
fn image_mime(b:&[u8])->Option<&'static str>{
    if b.starts_with(&[0xff,0xd8,0xff]){Some("image/jpeg")}else if b.starts_with(b"\x89PNG\r\n\x1a\n"){Some("image/png")}else if b.len()>=12&&&b[..4]==b"RIFF"&&&b[8..12]==b"WEBP"{Some("image/webp")}else{None}
}
static ACTIVE:RwLock<Option<Arc<Pack>>>=RwLock::new(None);
static DEFAULT:LazyLock<Arc<Pack>>=LazyLock::new(||Arc::new(Pack::decode(include_bytes!("../assets/default.saksham")).expect("bundled Saksham file passed validation")));
pub fn default_pack()->Arc<Pack>{DEFAULT.clone()}
pub fn default_subjects()->&'static Vec<Subject>{DEFAULT.curriculum.subjects.as_ref()}
pub fn current()->Arc<Pack>{ACTIVE.read().unwrap().clone().unwrap_or_else(||DEFAULT.clone())}
pub fn activate(pack:Arc<Pack>){*ACTIVE.write().unwrap()=Some(pack);}
pub fn subjects()->Arc<Vec<Subject>>{current().curriculum.subjects.clone()}
pub fn worksheets()->Arc<Vec<crate::worksheets::Sheet>>{current().materials.worksheets.clone()}
pub fn basic()->Arc<Vec<crate::basic::Sheet>>{current().materials.basic.clone()}
pub fn reading()->Arc<Vec<ReadingCard>>{current().materials.reading.clone()}
pub fn paragraphs()->Arc<Vec<ReadingCard>>{current().materials.paragraphs.clone()}
pub fn cards()->Arc<Vec<crate::pictures::Card>>{current().materials.pictures.clone()}
pub fn aba_plans()->Arc<Vec<AbaPlan>>{current().materials.aba_plans.clone()}

#[cfg(test)]
pub(crate) fn tiny_pack()->Pack {
    let mut p=crate::pack_store::class2(false,false);
    let mut subject=p.curriculum.subjects.iter().find(|s|s.id=="en").unwrap().clone();
    let mut topic=subject.topics[0].clone();topic.exercises.truncate(1);topic.recall.truncate(1);subject.topics=vec![topic.clone()];
    p.manifest.id="small-class-2".into();p.manifest.modules.basic=false;p.curriculum.subjects=Arc::new(vec![subject]);p.curriculum.english_math.clear();p.curriculum.competencies.clear();
    p.materials=Materials::default();p.assets=Arc::new(BTreeMap::new());
    p.plans=BTreeMap::from([(PlanId::File,Arc::new(DailyPlan{id:PlanId::File,version:2,days:vec![crate::daily_exercises::Day{number:1,tasks:vec![crate::daily_exercises::Task{id:"day-1-english".into(),subject:"en".into(),grade:2,goal:topic.title.clone(),source_label:"Prepared exercise".into(),source:crate::daily_exercises::Source::Lesson{topic:topic.id,index:0,recall:false}}]}]}))]);p
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn default_and_class_two_are_complete_declarative_files(){
        let default=crate::pack_store::bundled();default.validate().unwrap();
        let class2=crate::pack_store::class2(false,true);class2.validate().unwrap();
        assert_eq!(class2.manifest.classes,vec![2]);assert!(!class2.manifest.modules.aba);assert!(class2.materials.aba_plans.is_empty());
        assert!(class2.curriculum.subjects.iter().flat_map(|s|s.topics.iter()).all(|t|t.grade==2));
        assert_eq!(class2.paper("math",2,"new-activity",Paper::Digit).style,Paper::Ruled);
        assert!(class2.materials.tracing.keys().all(|s|s.split('/').nth(1)==Some("2")));
    }
    #[test]fn small_file_round_trip_and_reference_validation(){
        let mut p=tiny_pack();let bytes=p.encode().unwrap();assert!(bytes.len()<16000);let loaded=Pack::decode(&bytes).unwrap();assert_eq!(loaded.manifest,p.manifest);
        assert_eq!(loaded.plans[&PlanId::File].days.len(),1);
        let mut plan=(*p.plans[&PlanId::File]).clone();plan.days[0].tasks[0].source=crate::daily_exercises::Source::Lesson{topic:"missing".into(),index:0,recall:false};p.plans.insert(PlanId::File,Arc::new(plan));assert!(p.validate().is_err());
    }
    #[test]fn incompatible_capability_and_unexpected_personal_data_are_rejected(){
        let mut p=tiny_pack();p.manifest.capabilities.push("unsupported-algebra-v9".into());assert!(p.validate().is_err());p.manifest.capabilities.clear();
        let bytes=p.encode().unwrap();let mut entries=crate::pack_archive::read(&bytes).unwrap();let mut manifest:serde_json::Value=serde_json::from_slice(&entries["manifest.json"]).unwrap();manifest["answers"]=serde_json::json!({"student":"private"});entries.insert("manifest.json".into(),serde_json::to_vec(&manifest).unwrap());assert!(Pack::decode(&crate::pack_archive::write(&entries).unwrap()).is_err());
    }
    #[test]fn daily_task_occurrences_are_distinct(){let mut p=tiny_pack();let mut plan=(*p.plans[&PlanId::File]).clone();let mut day=plan.days[0].clone();day.number=2;plan.days.push(day.clone());p.plans.insert(PlanId::File,Arc::new(plan.clone()));assert!(p.validate().is_err());plan.days[1].tasks[0].id="day-2-english".into();p.plans.insert(PlanId::File,Arc::new(plan));p.validate().unwrap();}
}
