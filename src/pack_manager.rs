use crate::{pack_store,platform};
use dioxus::prelude::*;
use std::path::PathBuf;

#[component]
pub fn PackManager(root:PathBuf,activate:Callback<Option<pack_store::Selection>,Result<(),String>>,on_back:EventHandler<()>)->Element{
    let mut files=use_signal(||pack_store::registry(&root));
    let mut message=use_signal(String::new);let mut busy=use_signal(||false);
    let import_root=root.clone();
    let import=use_callback(crate::exercise_lock::guard(move |_|{
        if busy(){return;}busy.set(true);message.set(String::new());let root=import_root.clone();
        spawn(async move{
            match platform::pick_saksham().await {
                Ok(Some(bytes))=>match pack_store::install(&root,&bytes){Ok(s)=>{files.set(pack_store::registry(&root));message.set(format!("Imported {}. Choose Use file to open it.",s.title));},Err(e)=>message.set(e)},
                Ok(None)=>{},Err(e)=>message.set(e)
            }busy.set(false);
        });
    }));
    let share=use_callback(crate::exercise_lock::guard(move |_|{
        if busy(){return;}let pack=crate::saksham::current();match pack.encode(){
            Err(e)=>message.set(e),Ok(bytes)=>{busy.set(true);spawn(async move{if let Err(e)=platform::share_saksham(&format!("{}-{}.saksham",pack.manifest.id,pack.manifest.revision),bytes).await{message.set(e);}busy.set(false);});}
        }
    }));
    rsx!{
        section{class:"parent", "data-saksham-files":"true",
            button{disabled:busy()||crate::exercise_lock::locked(),onclick:crate::exercise_lock::guard(move |_|on_back.call(())),"‹ For parents"}
            h1{"Saksham learning files"}
            p{"Current: {crate::saksham::current().manifest.title}"}
            p{"Load subjects, study materials and a daily plan. Your answers, handwriting and observations stay on this device."}
            div{class:"actions",
                button{disabled:busy()||crate::exercise_lock::locked(),onclick:move |_|import.call(()),"Import Saksham file"}
                button{disabled:busy()||crate::exercise_lock::locked(),onclick:move |_|share.call(()),"Share current learning file"}
                button{disabled:busy()||crate::exercise_lock::locked(),onclick:crate::exercise_lock::guard(move |_|{if let Err(e)=activate.call(None){message.set(e);}}),"Use bundled default"}
            }
            if busy(){p{role:"status","Working…"}}
            if !message().is_empty(){p{role:"status","{message}"}}
            match files(){
                Err(error)=>rsx!{p{role:"alert","{error}"}},
                Ok(registry)=>rsx!{div{class:"cards",
                    for selection in registry.installed.iter().rev().cloned(){
                        div{class:"card",key:"{selection.id}-{selection.revision}",
                            h2{"{selection.title}"}p{"Revision {selection.revision}"}
                            button{disabled:busy()||crate::exercise_lock::locked(),onclick:crate::exercise_lock::guard(move |_|{if let Err(e)=activate.call(Some(selection.clone())){message.set(e);}}),"Use file"}
                        }
                    }
                }}
            }
        }
    }
}
