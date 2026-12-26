//! Architectural fitness checks parse Rust, including imports hidden in groups or aliases.
use proc_macro2::{TokenStream, TokenTree};
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
};
use syn::{
    visit::{self, Visit},
    Item, UseTree,
};

#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Core,
    Domain,
    Infrastructure,
}

fn imports(tree: &UseTree, prefix: Vec<String>, out: &mut Vec<(Vec<String>, Option<String>)>) {
    match tree {
        UseTree::Path(item) => {
            let mut p = prefix;
            p.push(item.ident.to_string());
            imports(&item.tree, p, out);
        }
        UseTree::Group(group) => {
            for item in &group.items {
                imports(item, prefix.clone(), out);
            }
        }
        UseTree::Name(item) => {
            let name = item.ident.to_string();
            let mut p = prefix;
            if name != "self" {
                p.push(name.clone());
            }
            let alias = if name == "self" {
                p.last().cloned()
            } else {
                Some(name)
            };
            out.push((p, alias));
        }
        UseTree::Rename(item) => {
            let mut p = prefix;
            if item.ident != "self" {
                p.push(item.ident.to_string());
            }
            out.push((p, Some(item.rename.to_string())));
        }
        UseTree::Glob(_) => {
            let mut p = prefix;
            p.push("*".into());
            out.push((p, None));
        }
    }
}

struct Boundary {
    layer: Layer,
    module: Vec<String>,
    aliases: BTreeMap<String, Vec<String>>,
    file: PathBuf,
    allowed_sources: PathBuf,
    errors: Vec<String>,
}

impl Boundary {
    fn canonical(&self, input: &[String]) -> Vec<String> {
        let mut p = input.to_vec();
        // Rust names cannot form an infinite alias chain in a compiling crate.
        for _ in 0..self.aliases.len() + 1 {
            let Some(first) = p.first() else {
                return p;
            };
            if let Some(target) = self.aliases.get(first) {
                if target == &p[..1] {
                    break;
                }
                let mut next = target.clone();
                next.extend_from_slice(&p[1..]);
                p = next;
            } else {
                break;
            }
        }
        if p.first().is_some_and(|s| s == "self" || s == "super") {
            let mut resolved = vec!["crate".into()];
            resolved.extend(self.module.clone());
            while p.first().is_some_and(|s| s == "self" || s == "super") {
                if p.remove(0) == "super" && resolved.len() > 1 {
                    resolved.pop();
                }
            }
            resolved.extend(p);
            p = resolved;
        }
        p
    }

    fn check(&mut self, input: Vec<String>) {
        let p = self.canonical(&input);
        let names: Vec<&str> = p.iter().map(String::as_str).collect();
        let root = names.first().copied().unwrap_or("");
        let second = names.get(1).copied().unwrap_or("");
        let host = ["fs", "io", "net", "process", "thread", "env"];
        let views = [
            "presentation",
            "persistence",
            "activity",
            "appearance",
            "authoring",
            "basic",
            "daily_exercises",
            "exercise_lock",
            "focus",
            "keypad",
            "literacy",
            "math_help",
            "parent",
            "pictures",
            "rough_sheet",
            "tracing_practice",
            "worksheets",
            "writing",
        ];
        let forbidden = if self.layer == Layer::Infrastructure {
            root == "dioxus"
                || (root == "crate" && views.contains(&second))
                || (names == ["crate", "*"])
        } else {
            ["dioxus", "jni", "ndk_context", "saksham"].contains(&root)
                || (root == "crate"
                    && ["presentation", "infrastructure", "platform", "persistence"]
                        .contains(&second))
                || (root == "std" && host.contains(&second))
                || (root == "std"
                    && names.iter().any(|s| ["SystemTime", "Instant"].contains(s))
                    && names.last() == Some(&"now"))
                || (names == ["std", "time", "*"] || names == ["time", "*"])
                || (root == "time"
                    && names.contains(&"OffsetDateTime")
                    && names
                        .last()
                        .is_some_and(|s| ["now_utc", "now_local"].contains(s)))
                || (self.layer == Layer::Domain
                    && root == "crate"
                    && (second == "application" || names == ["crate", "*"]))
        };
        if forbidden {
            self.errors
                .push(format!("forbidden dependency: {}", p.join("::")));
        }
    }

    fn collect<'a>(&mut self, items: impl Iterator<Item = &'a Item>) {
        for item in items {
            let mut found = Vec::new();
            match item {
                Item::Use(item) => imports(&item.tree, Vec::new(), &mut found),
                Item::ExternCrate(item) => found.push((
                    vec![item.ident.to_string()],
                    Some(
                        item.rename
                            .as_ref()
                            .map_or_else(|| item.ident.to_string(), |(_, name)| name.to_string()),
                    ),
                )),
                _ => {}
            }
            for (target, alias) in found {
                if let Some(alias) = alias {
                    if target != [alias.clone()] {
                        self.aliases.insert(alias, target);
                    }
                }
            }
        }
    }

    fn module_source(&mut self, meta: &syn::Meta) {
        if meta.path().is_ident("path") {
            if let syn::Meta::NameValue(value) = meta {
                if let syn::Expr::Lit(expr) = &value.value {
                    if let syn::Lit::Str(value) = &expr.lit {
                        let candidate =
                            normalized(&self.file.parent().unwrap().join(value.value()));
                        if !candidate.starts_with(&self.allowed_sources) {
                            self.errors
                                .push("module path escapes its source layer".into());
                        }
                    }
                }
            }
        }
        if let syn::Meta::List(list) = meta {
            if list.path.is_ident("cfg_attr") {
                match list.parse_args_with(
                    syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                ) {
                    Ok(args) => {
                        for attr in args.iter().skip(1) {
                            self.module_source(attr);
                        }
                    }
                    Err(error) => self.errors.push(format!("invalid cfg_attr: {error}")),
                }
            }
        }
    }

    fn macro_tokens(&mut self, stream: TokenStream) {
        let tokens: Vec<_> = stream.into_iter().collect();
        for (i, token) in tokens.iter().enumerate() {
            if let TokenTree::Group(group) = token {
                self.macro_tokens(group.stream());
            }
            if let TokenTree::Ident(name) = token {
                let mut p = vec![name.to_string()];
                let mut j = i + 1;
                while j + 2 < tokens.len() {
                    let colons = matches!(&tokens[j],TokenTree::Punct(c) if c.as_char()==':')
                        && matches!(&tokens[j+1],TokenTree::Punct(c) if c.as_char()==':');
                    if !colons {
                        break;
                    }
                    if let TokenTree::Ident(next) = &tokens[j + 2] {
                        p.push(next.to_string());
                        j += 3;
                    } else {
                        break;
                    }
                }
                if p.len() > 1 {
                    self.check(p);
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for Boundary {
    fn visit_file(&mut self, node: &'ast syn::File) {
        self.collect(node.items.iter());
        visit::visit_file(self, node);
    }
    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        let mut paths = Vec::new();
        imports(&node.tree, Vec::new(), &mut paths);
        for (path, _) in paths {
            self.check(path);
        }
    }
    fn visit_item_extern_crate(&mut self, node: &'ast syn::ItemExternCrate) {
        self.check(vec![node.ident.to_string()]);
    }
    fn visit_path(&mut self, node: &'ast syn::Path) {
        self.check(node.segments.iter().map(|s| s.ident.to_string()).collect());
        visit::visit_path(self, node);
    }
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        let old = self.aliases.clone();
        self.module.push(node.ident.to_string());
        if let Some((_, items)) = &node.content {
            self.collect(items.iter());
        }
        visit::visit_item_mod(self, node);
        self.module.pop();
        self.aliases = old;
    }
    fn visit_block(&mut self, node: &'ast syn::Block) {
        let old = self.aliases.clone();
        self.collect(node.stmts.iter().filter_map(|s| {
            if let syn::Stmt::Item(item) = s {
                Some(item)
            } else {
                None
            }
        }));
        visit::visit_block(self, node);
        self.aliases = old;
    }
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        let name = node
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        self.check(
            node.path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect(),
        );
        if name == "include" {
            self.errors.push(
                "include! hides source from boundary checks; declare a module instead".into(),
            );
        }
        self.macro_tokens(node.tokens.clone());
    }
    fn visit_attribute(&mut self, node: &'ast syn::Attribute) {
        self.module_source(&node.meta);
        visit::visit_attribute(self, node);
    }
}

fn normalized(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            _ => out.push(part.as_os_str()),
        }
    }
    out
}

fn violations(
    layer: Layer,
    module: &[&str],
    file: &Path,
    allowed: &Path,
    source: &str,
) -> Vec<String> {
    let parsed = match syn::parse_file(source) {
        Ok(value) => value,
        Err(error) => return vec![format!("invalid Rust source: {error}")],
    };
    let mut check = Boundary {
        layer,
        module: module.iter().map(|s| (*s).into()).collect(),
        aliases: BTreeMap::new(),
        file: file.to_owned(),
        allowed_sources: allowed.to_owned(),
        errors: Vec::new(),
    };
    check.visit_file(&parsed);
    check.errors.sort();
    check.errors.dedup();
    check.errors
}

fn rust_files(root: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn repository_rust_respects_layer_boundaries() {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let app = core
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("src/infrastructure");
    let mut files = Vec::new();
    rust_files(&core, &mut files);
    rust_files(&app, &mut files);
    let mut errors = Vec::new();
    for file in files {
        let (layer, base, allowed) = if file.starts_with(core.join("domain")) {
            (Layer::Domain, &core, core.join("domain"))
        } else if file.starts_with(&core) {
            (Layer::Core, &core, core.clone())
        } else {
            (Layer::Infrastructure, &app, app.clone())
        };
        let relative = file.strip_prefix(base).unwrap();
        let mut module: Vec<String> = relative
            .with_extension("")
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        if layer == Layer::Domain {
            module.remove(0);
        }
        if layer == Layer::Infrastructure {
            module.insert(0, "infrastructure".into());
        }
        if module.last().is_some_and(|s| s == "mod" || s == "lib") {
            module.pop();
        }
        let names: Vec<_> = module.iter().map(String::as_str).collect();
        for error in violations(
            layer,
            &names,
            &file,
            &allowed,
            &fs::read_to_string(&file).unwrap(),
        ) {
            errors.push(format!("{}: {error}", file.display()));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

fn domain(source: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/domain");
    violations(
        Layer::Domain,
        &["example"],
        &root.join("example.rs"),
        &root,
        source,
    )
}

#[test]
fn rejects_grouped_renamed_and_reexported_imports() {
    for source in [
        "use std::{fs as disk, collections::BTreeMap};",
        "use crate::{application as ops, state::State};",
        "pub use dioxus::prelude::*;",
        "extern crate jni as bridge;",
    ] {
        assert!(!domain(source).is_empty(), "{source}");
    }
}
#[test]
fn rejects_aliases_and_relative_application_paths() {
    for source in [
        "use std as host; fn work(){host::fs::read(\"x\");}",
        "use crate as root; fn work(){root::application::run();}",
        "mod nested {fn work(){super::super::application::run();}}",
    ] {
        assert!(!domain(source).is_empty(), "{source}");
    }
}
#[test]
fn rejects_paths_in_macro_arguments_and_hidden_includes() {
    for source in [
        "fn work(){delegate!(std::fs::read(\"x\"));}",
        "include!(concat!(env!(\"OUT_DIR\"),\"/hidden.rs\"));",
        "fn work(){let now=time::OffsetDateTime::now_utc();}",
        "use std::time::Instant as Timer; fn work(){Timer::now();}",
        "use std::time::*; fn work(){SystemTime::now();}",
        "use time::*; fn work(){OffsetDateTime::now_utc();}",
    ] {
        assert!(!domain(source).is_empty(), "{source}");
    }
}
#[test]
fn permits_harmless_comments_strings_and_model_imports() {
    assert!(domain("// std::fs::read(path)\nuse crate::state::State; fn text(){log!(\"crate::application::run()\");}").is_empty());
    assert!(domain("use crate::state::{self, State}; mod tests {use super::*;}").is_empty());
}
#[test]
fn rejects_broad_root_globs_and_layer_escaping_module_paths() {
    assert!(!domain("use crate::*;").is_empty());
    for source in [
        "#[path=\"../application/state.rs\"] mod hidden;",
        "#[cfg_attr(unix,path=\"../application/state.rs\")] mod hidden;",
        "#[cfg_attr(unix,cfg_attr(feature=\"extra\",path=\"../application/state.rs\"))] mod hidden;",
    ] { assert!(!domain(source).is_empty(), "{source}"); }
}
#[test]
fn infrastructure_rejects_ui_modules_and_aliases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/infrastructure");
    for source in [
        "use crate::{writing::InkPad, state::State};",
        "use crate as root; fn render(){root::presentation::draw();}",
    ] {
        assert!(
            !violations(
                Layer::Infrastructure,
                &["infrastructure", "example"],
                &root.join("example.rs"),
                &root,
                source
            )
            .is_empty(),
            "{source}"
        );
    }
}
#[test]
fn invalid_rust_is_not_silently_skipped() {
    assert!(!domain("fn broken(").is_empty());
}
