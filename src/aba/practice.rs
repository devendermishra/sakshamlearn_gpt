use super::home_plans;
use crate::{
    language::Language,
    pictures::{self, Image},
};
use dioxus::prelude::*;
use std::path::PathBuf;

use saksham_core::aba_practice::*;

#[component]
pub(super) fn Practice(
    directory: PathBuf,
    language: Language,
    selected: String,
    flashcards: bool,
    on_select: EventHandler<String>,
) -> Element {
    let path = directory.join("aba-exercises.json");
    let (mut progress, loaded) = crate::persistence::use_loaded(|| {
        crate::infrastructure::storage::load_local::<Progress>(&path).map_err(|e| e.to_string())
    });
    let failed = use_signal(|| false);
    let mut show_labels = use_signal(|| true);
    let mut hidden = use_signal(String::new);
    let save_progress = crate::persistence::use_saver(path.clone(), failed);
    let persist = use_callback(move |next: Progress| {
        save_progress.call(next.clone());
        progress.set(next);
    });
    let selection_to_save = selected.clone();
    let can_save = loaded.is_ok();
    use_effect(move || {
        if !can_save {
            return;
        }
        let mut n = progress();
        if n.selected != selection_to_save {
            n.selected = selection_to_save.clone();
            persist.call(n);
        }
    });
    let is_speech = selected == "speech";
    let item = activity(&selected);
    let ids: Vec<&str> = if is_speech {
        pictures::CARDS
            .iter()
            .filter(|c| c.id.starts_with("speech-"))
            .map(|c| c.id.as_str())
            .collect()
    } else {
        cards(&selected).iter().map(|id| resolved(id)).collect()
    };
    let round = progress
        .read()
        .activities
        .get(&selected)
        .cloned()
        .unwrap_or_default();
    let edit_selected = selected.clone();
    let record_selected = selected.clone();
    let record = use_callback(crate::exercise_lock::guard(move |response: String| {
        let mut next = progress();
        let r = next.activities.entry(record_selected.clone()).or_default();
        r.responses.insert(r.position, response);
        r.position += 1;
        r.helped = false;
        r.boundary = r.position % 3 == 0;
        persist.call(next);
    }));
    let edit = use_callback(move |r: Round| {
        let mut next = progress();
        next.activities.insert(edit_selected.clone(), r);
        persist.call(next);
    });
    if loaded.is_err() {
        return rsx! {p {role:"alert",{language.text("सहेजा अभ्यास नहीं खुला। वापस जाकर फिर कोशिश करें।","Saved practice could not be opened. Go back and try again.")}}};
    }
    rsx! {
     section { class:"aba-practice",
      crate::exercise_lock::LockControl { language }
      h2 { {if flashcards {language.text("चित्र कार्ड","Flashcards")} else {language.text("अभ्यास","Exercises")}} }
      label { {language.text("अभ्यास चुनें","Choose practice")}
       select { disabled: crate::exercise_lock::locked(), value:"{selected}",onchange:crate::exercise_lock::guard(move|e:Event<FormData>|{let id=e.value();let mut n=progress();n.selected=id.clone();persist.call(n);on_select.call(id);}),
        for plan in home_plans::PLANS {
         optgroup { label:language.text(plan.hindi_title,plan.title),
          for a in plan.activities {option {value:a.id,{language.text(a.hindi_title,a.title)}}}
         }
        }
        option {value:"speech",{language.text("बोलने के कार्ड","Speech practice")}}
       }
      }
      if failed(){p {role:"alert",{language.text("अभ्यास नहीं सहेजा गया।","Practice could not be saved.")}} button {onclick:move|_|persist.call(progress()),{language.text("फिर सहेजें","Retry save")}}}
      if flashcards {
       label {input {r#type:"checkbox",checked:show_labels(),onchange:move|e|show_labels.set(e.checked())} {language.text("शब्द दिखाएँ","Show labels")}}
       if is_speech {p {{language.text("मूल कार्ड पर छपे शब्द तस्वीर में बने रहते हैं।","Original cards retain their printed labels inside the picture.")}}}
       div {class:"flashcard-grid",
        for id in ids {
         if let Some(card)=pictures::card(id) {
          article {class:"flashcard",key:"{id}",
           Image {id:id.to_string(),language}
           if show_labels(){h3 {"{card.label(language)}"} if !card.sound.is_empty(){p {"{card.sound}"}}}
           details {summary {{language.text("बड़ों के लिए / स्रोत","Adult notes / source")}}
            p {"{card.source}" if card.page>0 {" · {language.text(\"पन्ना\",\"Page\")} {card.page}"}}
            if !card.sound.is_empty(){p {{language.text("मूल कार्ड का ध्वनि संकेत; बड़े बोलकर उदाहरण दें।","Original card sound prompt; an adult models the practice.")}}}
           }
          }
         }
        }
       }
      } else if round.paused {
       h3 {{language.text("थोड़ा आराम करें","Take a short break")}}
       button {class:"primary",onclick:move|_|{let mut r=round.clone();r.paused=false;edit.call(r);},{language.text("जारी रखें","Continue")}}
      } else if round.boundary {
       h3 {{language.text("तीन अभ्यास पूरे","Three tasks practised")}}
       p {{language.text("फिर से करें या अगले तीन अभ्यास चुनें।","Repeat this round or continue with three more tasks.")}}
       button { disabled: crate::exercise_lock::locked(),onclick:crate::exercise_lock::guard({let r=round.clone();move|_|{let mut r=r.clone();r.position=r.position.saturating_sub(3);r.boundary=false;r.choices.retain(|p,_|*p<r.position);edit.call(r);}}),{language.text("दोहराएँ","Repeat")}}
       button { disabled: crate::exercise_lock::locked(),class:"primary",onclick:crate::exercise_lock::guard({let r=round.clone();move|_|{let mut r=r.clone();r.boundary=false;edit.call(r);}}),{language.text("अगले तीन","Next three")}}
       button {onclick:move|_|{let mut r=round.clone();r.paused=true;edit.call(r);},{language.text("आराम करें","Take a break")}}
      } else if !ids.is_empty() {
       {
        let position=round.position;
        let mode=if is_speech {Mode::Name}else{mode(&selected,position)};
        let current=ids[(position/3)%ids.len()];
        let other=ids[((position/3)+1)%ids.len()];
        let card=pictures::card(current).unwrap();
        let title=card.label(language);
        let model=if is_speech {format!("{} {}",card.sound,title)}else{item.map(|a|language.text(a.hindi_prompt,a.prompt).to_string()).unwrap_or_default()};
        let prompt=match mode {
         Mode::Identify=>format!("{}: {title}",language.text("छुएँ","Tap")),Mode::Match=>language.text("वही तस्वीर ढूँढें।","Find the same picture.").into(),
         Mode::Sort=>language.text("यह किस समूह में है?","Which group does this belong to?").into(),
         Mode::Pattern=>language.text("क्रम में अगला चित्र चुनें।","Choose the next picture in the pattern.").into(),
         Mode::YesNo=>format!("{} {}?",language.text("क्या यह है:","Is this a"),if position%2==0 {title}else{pictures::card(other).unwrap().label(language)}),
         Mode::Name=>language.text("यह क्या है? नाम बोलें या इशारा करें।","What is this? Say its name or point.").into(),
         Mode::Adult=>cue(&selected,language,item.map(|a|language.text(a.hindi_prompt,a.prompt)).unwrap_or(""))
        };
        let expected=match mode {Mode::YesNo=>usize::from(position%2!=0),Mode::Sort=>usize::from(card.category=="bird"),_=>position%2};
        let mut choices=if expected==0 {vec![current,other]}else{vec![other,current]};
        for id in ["ball","pencil","cup","apple","dog","car"] {
            if choices.len()==4 {break;}
            let candidate=pictures::card(id).unwrap();
            if !choices.iter().any(|old|pictures::card(old).unwrap().en==candidate.en) {choices.push(id);}
        }
        let chosen=round.choices.get(&position).copied();
        let interactive=matches!(mode,Mode::Identify|Mode::Match|Mode::Sort|Mode::Pattern|Mode::YesNo);
        let response=if round.helped {"With help"}else{"Independent"};
        rsx! {
         div {key:"{selected}-{position}",
          p {"{position%3+1} / 3"}
          button {onclick:{let r=round.clone();move|_|{let mut r=r.clone();r.paused=true;edit.call(r);}},{language.text("आराम करें","Take a break")}}
          h3 {"{prompt}"}
          if mode!=Mode::Identify && mode!=Mode::Pattern {
           if hidden()!=format!("{selected}-{position}") {Image {id:current.to_string(),language}}
           button {onclick:{let key=format!("{selected}-{position}");move|_|{if hidden()==key{hidden.set(String::new());}else{hidden.set(key.clone());}}},{language.text("तस्वीर छिपाएँ / दिखाएँ","Hide / show picture")}}
          }
          if mode==Mode::Pattern {
           div {class:"pattern-strip",Image {id:current.to_string(),language,compact:true} Image {id:other.to_string(),language,compact:true} Image {id:current.to_string(),language,compact:true} Image {id:other.to_string(),language,compact:true} strong {"?"}}
          }
          if interactive {
           div {class:"picture-choices",
            for i in 0..if mode==Mode::YesNo {2}else{4} {
             button {disabled:chosen==Some(expected),aria_pressed:chosen==Some(i),
              class:if chosen==Some(i) {if i==expected {"answer-choice answer-correct"}else{"answer-choice answer-wrong"}}else{"answer-choice"},
              onclick:{let r=round.clone();move|_|{let mut r=r.clone();r.choices.insert(position,i);if i!=expected{r.helped=true;}edit.call(r);}},
              if chosen==Some(i) {span {class:"choice-mark",aria_hidden:"true",if i==expected {"✓"}else{"✕"}}}
              if mode==Mode::YesNo {{if i==0{language.text("हाँ","Yes")}else{language.text("नहीं","No")}}}
              else if mode==Mode::Sort {{match i {0=>language.text("वाहन","Transport"),1=>language.text("पक्षी","Bird"),2=>language.text("खाना","Food"),_=>language.text("घर की चीज़","Household object")}}}
              else {Image {id:choices[i].to_string(),language}}
             }
            }
           }
           if let Some(answer)=chosen {p {class:if answer==expected {"answer-feedback correct"}else{"answer-feedback incorrect"},role:"status",{if answer==expected {language.text("अच्छा प्रयास!","Well done!")}else{language.text("फिर देखें और कोशिश करें।","Look again and try once more.")}}}}
           if chosen==Some(expected){button { disabled: crate::exercise_lock::locked(),class:"primary",onclick:crate::exercise_lock::guard(move|_|record.call(response.to_string())),{language.text("अगला","Next")}}}
          }
          details {class:"learner-help",summary {{language.text("बड़ों के लिए उदाहरण","Adult model")}} p {"{model}"}}
          p {{language.text("बड़े जवाब दर्ज करें।","An adult records the response.")}}
          div {class:"actions",
           button { disabled: crate::exercise_lock::locked(),onclick:crate::exercise_lock::guard(move|_|record.call("Independent".into())),{language.text("खुद किया","Independent")}}
           button { disabled: crate::exercise_lock::locked(),onclick:crate::exercise_lock::guard(move|_|record.call("With help".into())),{language.text("मदद से किया","With help")}}
           button { disabled: crate::exercise_lock::locked(),onclick:crate::exercise_lock::guard(move|_|record.call("Try later".into())),{language.text("बाद में करें","Try later")}}
          }
         }
        }
       }
      }
     }
    }
}

pub(super) fn last_activity(directory: &std::path::Path) -> String {
    let id = crate::infrastructure::storage::load_local::<Progress>(
        &directory.join("aba-exercises.json"),
    )
    .unwrap_or_default()
    .selected;
    if id == "speech" || activity(&id).is_some() {
        id
    } else {
        "fruit".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_checklist_activity_has_cards() {
        let mut count = 0;
        for a in home_plans::PLANS.iter().flat_map(|p| p.activities) {
            count += 1;
            assert!(!cards(a.id).is_empty(), "{}", a.id);
            for id in cards(a.id) {
                assert!(pictures::card(resolved(id)).is_some(), "{}: {}", a.id, id);
            }
        }
        assert_eq!(count, 30);
    }
    #[test]
    fn rounds_persist_without_checklist_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("aba.json");
        let mut p = Progress::default();
        let r = p.activities.entry("fruit".into()).or_default();
        r.position = 3;
        r.boundary = true;
        r.responses.insert(2, "With help".into());
        crate::infrastructure::storage::save_local(&path, &p).unwrap();
        let p: Progress = crate::infrastructure::storage::load_local(&path).unwrap();
        assert_eq!(p.activities["fruit"].responses[&2], "With help");
        assert!(p.activities["fruit"].boundary);
        assert!(serde_json::from_str::<Progress>("{}")
            .unwrap()
            .activities
            .is_empty());
    }
    #[test]
    fn task_modes_cover_picture_practice() {
        assert_eq!(mode("fruit", 0), Mode::Identify);
        assert_eq!(mode("fruit", 1), Mode::Match);
        assert_eq!(mode("fruit", 2), Mode::Name);
        assert_eq!(mode("transport-birds", 2), Mode::Sort);
        assert_eq!(mode("pattern-box", 0), Mode::Pattern);
        assert_eq!(mode("yes-no", 0), Mode::YesNo);
    }
}
