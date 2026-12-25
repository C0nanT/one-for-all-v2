//! Fails when a module depends on another one. The rules are described in `AGENTS.md`, under "Modules".

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The only module that may use what another module exposes at its root.
const HOME: &str = "home";

struct Source {
    path: String,
    text: String,
}

#[test]
fn the_application_respects_the_module_boundaries() {
    let mut sources = Vec::new();
    for folder in ["src", "resources/js"] {
        read_sources(folder, &mut sources);
    }

    for area in [
        "src/modules/",
        "src/shared/",
        "resources/js/modules/",
        "resources/js/pages/",
        "resources/js/shared/",
    ] {
        assert!(
            sources.iter().any(|source| source.path.starts_with(area)),
            "no source files in {area}"
        );
    }

    let violations = violations(&sources);

    assert!(
        violations.is_empty(),
        "module boundaries broken (see \"Modules\" in AGENTS.md):\n{}",
        violations.join("\n")
    );
}

#[test]
fn a_module_may_use_itself_the_shared_area_and_the_framework() {
    assert_accepts(
        "src/modules/accounts_payable/handlers/notes.rs",
        r##"
        use laravel::prelude::*;
        use crate::modules::accounts_payable::{models::{Account, Note as AccountNote}, period};
        use crate::shared::{self, User};
        use super::super::rules;
        use super::*;

        pub(in crate::modules::accounts_payable) fn show<'a>(quote: char) {
            shared::today();
            period::current();
            ::laravel::now();
        }

        mod nested { use super::super::super::period; }
        "##,
    );
}

#[test]
fn a_module_may_not_use_another_module() {
    for (text, reference) in [
        ("use crate::modules::home::sessions;", "crate::modules::home::sessions"),
        (
            "fn f() { crate::modules::home::login() }",
            "crate::modules::home::login",
        ),
        ("use crate::modules::home;", "crate::modules::home"),
        ("use super::super::home::Login;", "crate::modules::home::Login"),
        ("use self::super::super::home;", "crate::modules::home"),
        (
            "mod nested { fn f() { super::super::super::home::login() } }",
            "crate::modules::home::login",
        ),
        (
            "use crate::{shared, modules::{self, home::Login}};",
            "crate::modules::home::Login",
        ),
        ("use {crate::shared, crate::modules::home};", "crate::modules::home"),
        (
            "use crate::modules::{\n    home::{\n        Login,\n    },\n};",
            "crate::modules::home::Login",
        ),
        (
            "use crate::modules; fn f() { modules::home::login() }",
            "crate::modules::home::login",
        ),
        (
            "use crate::modules as all; use all::home::Login;",
            "crate::modules::home::Login",
        ),
        ("use crate::modules::*;", "crate::modules::*"),
        ("use super::super::*;", "crate::modules::*"),
        ("use crate::*;", "crate::*"),
        (
            "macro_rules! m { () => { $crate::modules::home::login() } }",
            "crate::modules::home::login",
        ),
        ("use crate::r#modules::home;", "crate::modules::home"),
        (
            "const Q: char = '\"'; use crate::modules::home;",
            "crate::modules::home",
        ),
        (
            "fn f<'a>(x: &'a str) { crate::modules::home::login() }",
            "crate::modules::home::login",
        ),
    ] {
        assert_rejects("src/modules/transport_card/tacom.rs", text, reference);
    }
}

#[test]
fn a_module_may_not_use_the_code_that_connects_the_modules() {
    assert_rejects(
        "src/modules/transport_card/mod.rs",
        "use crate::routes::web;",
        "crate::routes::web",
    );
}

#[test]
fn home_may_use_only_the_root_of_another_module() {
    let home = "src/modules/home/handlers/dashboard.rs";

    assert_accepts(
        home,
        "use crate::modules::accounts_payable::{self, Standing};
        fn f() { accounts_payable::default_month_standing(); accounts_payable::Standing::new(); }",
    );

    for (text, reference) in [
        (
            "use crate::modules::accounts_payable::models::Account;",
            "crate::modules::accounts_payable::models::Account",
        ),
        (
            "use crate::modules::accounts_payable; fn f() { accounts_payable::models::Account::all() }",
            "crate::modules::accounts_payable::models::Account::all",
        ),
        (
            "use crate::modules::accounts_payable::models; use models::Account;",
            "crate::modules::accounts_payable::models::Account",
        ),
        (
            "use crate::modules::accounts_payable::*;",
            "crate::modules::accounts_payable::*",
        ),
    ] {
        assert_rejects(home, text, reference);
    }
}

#[test]
fn the_shared_area_may_not_use_a_module() {
    assert_accepts("src/shared/user.rs", "use super::clock; use crate::shared::today;");
    assert_rejects(
        "src/shared/user.rs",
        "use crate::modules::home;",
        "crate::modules::home",
    );
    assert_rejects("src/shared/mod.rs", "use super::modules::home;", "crate::modules::home");
}

#[test]
fn comments_and_strings_are_not_rust_references() {
    assert_accepts(
        "src/shared/clock.rs",
        r###"
        // crate::modules::home
        /* /* nested */ crate::modules::home */
        const A: &str = "\" crate::modules::home";
        const B: &str = r#"" crate::modules::home"#;
        "###,
    );
    assert_rejects(
        "src/shared/clock.rs",
        r#"const URL: &str = "https://example.com/*"; use crate::modules::home;"#,
        "crate::modules::home",
    );
}

#[test]
fn code_that_connects_the_modules_may_use_any_of_them() {
    for path in ["src/app.rs", "src/routes/web.rs", "src/modules/mod.rs"] {
        assert_accepts(
            path,
            "use crate::modules::{home, transport_card::models::TransportCard};",
        );
    }
}

#[test]
fn a_frontend_module_may_use_itself_and_the_shared_area() {
    assert_accepts(
        "resources/js/modules/accounts-payable/forms/PaymentForm.tsx",
        "import { useForm } from '@inertiajs/react';
        import Button from '@/shared/components/Button';
        import type { Payment } from '@/modules/accounts-payable/types';
        import { payerColor } from '../payers';
        const text = <a href=\"/contas\">Don't</a>;",
    );
}

#[test]
fn a_frontend_module_may_not_use_another_module() {
    for (text, reference) in [
        ("import Login from '@/modules/home/Login';", "@/modules/home/Login"),
        ("import Login from \"../home/Login\";", "@/modules/home/Login"),
        (
            "import Login from './../../modules/home/Login';",
            "@/modules/home/Login",
        ),
        (
            "import Login from '@/shared/../modules/home/Login';",
            "@/modules/home/Login",
        ),
        ("import {\n    a,\n    b,\n} from '@/modules/home';", "@/modules/home"),
        ("import '@/modules/home/setup';", "@/modules/home/setup"),
        ("export * from '@/modules/home/types';", "@/modules/home/types"),
        ("const page = import(`@/modules/home/Login`);", "@/modules/home/Login"),
        (
            "type Counts = import('@/modules/home/types').Counts;",
            "@/modules/home/types",
        ),
        (
            "import.meta.glob('/resources/js/modules/*/*.tsx');",
            "@/modules/*/*.tsx",
        ),
        ("import app from '@/app';", "@/app"),
    ] {
        assert_rejects("resources/js/modules/transport-card/CardForm.tsx", text, reference);
    }
}

#[test]
fn the_shared_frontend_may_not_use_a_module() {
    let layout = "resources/js/shared/layouts/AppLayout.tsx";

    assert_accepts(layout, "import Icon from '../components/Icon';");
    assert_rejects(
        layout,
        "import Login from '../../modules/home/Login';",
        "@/modules/home/Login",
    );
}

#[test]
fn the_frontend_of_home_may_use_only_the_root_of_another_module() {
    let donut = "resources/js/modules/home/StatusDonut.tsx";

    assert_accepts(donut, "import { payers } from '@/modules/accounts-payable';");
    assert_rejects(
        donut,
        "import { payers } from '@/modules/accounts-payable/payers';",
        "@/modules/accounts-payable/payers",
    );
}

#[test]
fn a_page_follows_the_rules_of_the_module_that_renders_it() {
    let page = "resources/js/pages/Loans/Index.tsx";
    let own = "import Loan from '@/modules/book-loans/Loan';";
    let other = "import Card from '@/modules/transport-card/Card';";

    for render in [
        "inertia::render(\n    \"Loans/Index\", ())",
        "route.inertia(\"/loans\", \"Loans/Index\")",
    ] {
        let check = |text| violations(&[source("src/modules/book_loans/routes.rs", render), source(page, text)]);

        assert_eq!(check(own), Vec::<String>::new());
        assert_eq!(
            check(other),
            [format!("{page}: must not refer to `@/modules/transport-card/Card`")]
        );
    }
}

#[test]
fn a_page_that_no_module_renders_may_not_use_a_module() {
    let page = "resources/js/pages/Error.tsx";

    assert_accepts(page, "import Button from '@/shared/components/Button';");
    assert_rejects(
        page,
        "import Login from '@/modules/home/Login';",
        "@/modules/home/Login",
    );
}

#[test]
fn a_page_may_not_be_used_or_rendered_by_another_module() {
    let page = source("resources/js/pages/Login.tsx", "");
    let owner = source("src/modules/home/routes.rs", "render(\"Login\", ())");
    let card = source(
        "resources/js/modules/transport-card/Card.tsx",
        "import Login from '@/pages/Login';",
    );
    let other = source("src/modules/transport_card/routes.rs", "render(\"Login\", ())");

    assert_eq!(
        violations(&[page, owner, card, other]),
        [
            "resources/js/modules/transport-card/Card.tsx: must not refer to `@/pages/Login`",
            "resources/js/pages/Login.tsx: must not be rendered by more than one module (home, transport-card)",
        ]
    );
}

fn assert_accepts(path: &str, text: &str) {
    assert_eq!(violations(&[source(path, text)]), Vec::<String>::new(), "in: {text}");
}

fn assert_rejects(path: &str, text: &str, reference: &str) {
    let expected = format!("{path}: must not refer to `{reference}`");
    let found = violations(&[source(path, text)]);

    assert!(
        found.contains(&expected),
        "expected {expected:?}, found {found:?}, in: {text}"
    );
}

fn source(path: &str, text: &str) -> Source {
    Source {
        path: path.into(),
        text: text.into(),
    }
}

fn read_sources(folder: &str, sources: &mut Vec<Source>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    for entry in fs::read_dir(root.join(folder)).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{folder}/{}", entry.file_name().to_str().unwrap());

        if entry.file_type().unwrap().is_dir() {
            read_sources(&path, sources);
        } else if [".rs", ".ts", ".tsx", ".js", ".jsx"]
            .iter()
            .any(|extension| path.ends_with(extension))
        {
            sources.push(source(&path, &fs::read_to_string(root.join(&path)).unwrap()));
        }
    }
}

fn violations(sources: &[Source]) -> Vec<String> {
    let page_owners = page_owners(sources);
    let mut violations = Vec::new();

    for Source { path, text } in sources {
        let references = if let Some(file) = path.strip_prefix("src/") {
            forbidden_rust_references(file, text)
        } else if let Some(file) = path.strip_prefix("resources/js/") {
            forbidden_frontend_references(file, text, &page_owners)
        } else {
            Vec::new()
        };

        for reference in references {
            violations.push(format!("{path}: must not refer to `{reference}`"));
        }
    }

    for (page, owners) in page_owners.iter().filter(|(_, owners)| owners.len() > 1) {
        let owners = owners.iter().cloned().collect::<Vec<_>>().join(", ");
        violations.push(format!(
            "resources/js/pages/{page}.tsx: must not be rendered by more than one module ({owners})"
        ));
    }

    violations.sort();
    violations.dedup();
    violations
}

/// The part of the application a file belongs to. Code outside the modules and the shared area connects the modules.
#[derive(PartialEq)]
enum Area {
    Module(String),
    Shared,
}

/// A path as written in the code, with the Rust module it was written in.
struct RustPath {
    segments: Vec<String>,
    scope: Vec<String>,
    alias: Option<String>,
}

fn forbidden_rust_references(file: &str, text: &str) -> Vec<String> {
    let mut scope = segments(file.trim_end_matches(".rs"));
    scope.pop_if(|name| name == "mod");

    let area = match scope.as_slice() {
        [first, ..] if first == "shared" => Area::Shared,
        [first, name, ..] if first == "modules" => Area::Module(name.clone()),
        _ => return Vec::new(),
    };

    let paths = rust_paths(&rust_tokens(text), scope);

    paths
        .iter()
        .flat_map(|path| absolute_paths(&path.segments, &path.scope, &paths, 0))
        .filter(|target| !may_use_rust_path(&area, target))
        .map(|target| format!("crate::{}", target.join("::")))
        .collect()
}

fn may_use_rust_path(area: &Area, target: &[String]) -> bool {
    let target: Vec<&str> = target.iter().map(String::as_str).collect();

    match (area, target.as_slice()) {
        (_, [] | ["modules"] | ["shared", ..]) => true,
        (Area::Module(own), ["modules", name, ..]) if own == name => true,
        (Area::Module(own), ["modules", _, inside @ ..]) if own == HOME => match inside {
            [] => true,
            // A glob would hide which names come from the other module...
            [item] => *item != "*",
            // `Type::function` is still at the root, while `module::item` is deeper...
            [item, ..] => item.starts_with(char::is_uppercase),
        },
        _ => false,
    }
}

/// Resolves a path from the crate root, following the file's imports. Paths to other crates resolve to nothing.
fn absolute_paths(segments: &[String], scope: &[String], paths: &[RustPath], depth: usize) -> Vec<Vec<String>> {
    let Some((first, rest)) = segments.split_first() else {
        return Vec::new();
    };

    match first.as_str() {
        "crate" => vec![rest.to_vec()],
        "self" | "super" => {
            let mut parent = scope.to_vec();
            let relative = segments
                .iter()
                .take_while(|name| matches!(name.as_str(), "self" | "super"));
            let levels = relative.clone().filter(|name| *name == "super").count();
            parent.truncate(scope.len().saturating_sub(levels));

            vec![[&parent, &segments[relative.count()..]].concat()]
        }
        _ if depth == 4 => Vec::new(),
        name => paths
            .iter()
            .filter(|path| path.alias.as_deref() == Some(name))
            .flat_map(|import| {
                let segments = [&import.segments, rest].concat();
                absolute_paths(&segments, &import.scope, paths, depth + 1)
            })
            .collect(),
    }
}

fn rust_paths(tokens: &[String], mut scope: Vec<String>) -> Vec<RustPath> {
    let mut paths = Vec::new();
    let mut braces = Vec::new();
    let mut at = 0;

    while at < tokens.len() {
        match tokens[at].as_str() {
            "mod" if tokens.get(at + 2).is_some_and(|token| token == "{") => {
                scope.push(tokens[at + 1].clone());
                braces.push(true);
                at += 3;
            }
            "{" => {
                braces.push(false);
                at += 1;
            }
            "}" => {
                if braces.pop() == Some(true) {
                    scope.pop();
                }
                at += 1;
            }
            "use" => {
                at += 1;
                read_path(tokens, &mut at, Vec::new(), true, &scope, &mut paths);
            }
            // A leading `::` starts a path to another crate...
            "::" => {
                at += 1;
                read_path(tokens, &mut at, Vec::new(), false, &scope, &mut Vec::new());
            }
            token if is_name(token) => read_path(tokens, &mut at, Vec::new(), false, &scope, &mut paths),
            _ => at += 1,
        }
    }

    paths
}

/// Reads one path, or every path of a grouped import, and leaves `at` after it.
fn read_path(
    tokens: &[String],
    at: &mut usize,
    mut segments: Vec<String>,
    is_import: bool,
    scope: &[String],
    paths: &mut Vec<RustPath>,
) {
    let token = |at: usize| tokens.get(at).map_or("", String::as_str);

    if token(*at) == "{" {
        *at += 1;
        while !matches!(token(*at), "}" | "") {
            read_path(tokens, at, segments.clone(), is_import, scope, paths);
        }
        *at += 1;
        return;
    }

    if token(*at) != "*" && !is_name(token(*at)) {
        *at += 1;
        return;
    }

    segments.push(token(*at).into());
    *at += 1;

    if token(*at) == "::" && (matches!(token(*at + 1), "{" | "*") || is_name(token(*at + 1))) {
        *at += 1;
        return read_path(tokens, at, segments, is_import, scope, paths);
    }

    if segments.len() > 1 {
        segments.pop_if(|name| name == "self");
    }

    let mut alias = segments.last().cloned();
    if is_import && token(*at) == "as" {
        alias = Some(token(*at + 1).into());
        *at += 2;
    }

    paths.push(RustPath {
        segments,
        scope: scope.to_vec(),
        alias: alias.filter(|_| is_import),
    });
}

/// Splits Rust code into names, `::`, and single symbols, without comments, strings, characters, and lifetimes.
fn rust_tokens(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let starts_with = |at: usize, prefix: &str| prefix.chars().enumerate().all(|(i, c)| chars.get(at + i) == Some(&c));
    let is_name_char = |at: usize| chars.get(at).is_some_and(|c| c.is_alphanumeric() || *c == '_');
    let mut tokens = Vec::new();
    let mut at = 0;

    while at < chars.len() {
        if starts_with(at, "//") {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
        } else if starts_with(at, "/*") {
            let mut depth = 0;
            while at < chars.len() {
                if starts_with(at, "/*") {
                    depth += 1;
                    at += 2;
                } else if starts_with(at, "*/") {
                    depth -= 1;
                    at += 2;
                } else {
                    at += 1;
                }
                if depth == 0 {
                    break;
                }
            }
        } else if chars[at] == '"' {
            at += 1;
            while at < chars.len() && chars[at] != '"' {
                at += if chars[at] == '\\' { 2 } else { 1 };
            }
            at += 1;
        } else if chars[at] == '\'' {
            if starts_with(at + 1, "\\") {
                at += 3;
                while at < chars.len() && chars[at] != '\'' {
                    at += 1;
                }
                at += 1;
            } else if starts_with(at + 2, "'") {
                at += 3;
            } else {
                at += 1;
                while is_name_char(at) {
                    at += 1;
                }
            }
        } else if is_name_char(at) {
            let start = at;
            while is_name_char(at) {
                at += 1;
            }

            let name: String = chars[start..at].iter().collect();
            let hashes = chars[at..].iter().take_while(|c| **c == '#').count();
            let is_raw = matches!(name.as_str(), "r" | "br" | "cr");

            if is_raw && starts_with(at + hashes, "\"") {
                let end = format!("\"{}", "#".repeat(hashes));
                at += hashes + 1;
                while at < chars.len() && !starts_with(at, &end) {
                    at += 1;
                }
                at += end.len();
            } else if name == "r" && hashes == 1 {
                at += 1;
            } else {
                tokens.push(name);
            }
        } else if starts_with(at, "::") {
            tokens.push("::".into());
            at += 2;
        } else {
            if !chars[at].is_whitespace() {
                tokens.push(chars[at].into());
            }
            at += 1;
        }
    }

    tokens
}

/// The frontend modules that render each page, by page name, as in `inertia::render("Loans/Index", ..)`.
type PageOwners = BTreeMap<String, BTreeSet<String>>;

fn page_owners(sources: &[Source]) -> PageOwners {
    let mut owners = PageOwners::new();

    for Source { path, text } in sources {
        let Some(file) = path.strip_prefix("src/modules/") else {
            continue;
        };
        let module = segments(file.trim_end_matches(".rs"))[0].replace('_', "-");

        let rendered = text.split("render(").skip(1);
        let routed = text
            .split(".inertia(")
            .skip(1)
            .filter_map(|call| Some(call.split_once(',')?.1));

        for call in rendered.chain(routed) {
            let name = call
                .trim_start()
                .strip_prefix('"')
                .and_then(|name| name.split_once('"'));
            if let Some((page, _)) = name {
                owners.entry(page.into()).or_default().insert(module.clone());
            }
        }
    }

    owners
}

fn forbidden_frontend_references(file: &str, text: &str, page_owners: &PageOwners) -> Vec<String> {
    let path = segments(file);
    let Some(area) = frontend_area(&path, page_owners) else {
        return Vec::new();
    };

    frontend_paths(&path[..path.len() - 1], text)
        .into_iter()
        .filter(|target| !may_use_frontend_path(&area, target, page_owners))
        .map(|target| format!("@/{}", target.join("/")))
        .collect()
}

fn frontend_area(path: &[String], page_owners: &PageOwners) -> Option<Area> {
    match path {
        [first, ..] if first == "shared" => Some(Area::Shared),
        [first, name, ..] if first == "modules" => Some(Area::Module(name.clone())),
        [first, page @ ..] if first == "pages" => {
            let page = page.join("/");
            let page = page.split_once('.').map_or(page.as_str(), |(name, _)| name);
            let owner = page_owners.get(page).and_then(BTreeSet::first);

            Some(owner.map_or(Area::Shared, |module| Area::Module(module.clone())))
        }
        _ => None,
    }
}

fn may_use_frontend_path(area: &Area, target: &[String], page_owners: &PageOwners) -> bool {
    let is_root_of_a_module = match target {
        [first, _] => first == "modules",
        [first, _, file] => first == "modules" && file.split('.').next() == Some("index"),
        _ => false,
    };

    match frontend_area(target, page_owners) {
        Some(Area::Shared) => true,
        Some(target) if target == *area => true,
        _ => *area == Area::Module(HOME.into()) && is_root_of_a_module,
    }
}

/// Finds every quoted path inside `resources/js`, whatever the statement around it, so no kind of import is missed.
/// Commented-out code counts too: telling it apart from text and expressions in TSX would take a full parser.
fn frontend_paths(folder: &[String], text: &str) -> Vec<Vec<String>> {
    text.char_indices()
        .filter(|(_, quote)| matches!(quote, '\'' | '"' | '`'))
        .filter_map(|(at, quote)| {
            let path = text[at + 1..].split([quote, '\n']).next()?;

            if let Some(path) = path.strip_prefix("@/").or(path.strip_prefix("/resources/js/")) {
                frontend_path(&[], path)
            } else if matches!(path, "." | "..") || path.starts_with("./") || path.starts_with("../") {
                frontend_path(folder, path)
            } else {
                None
            }
        })
        .collect()
}

/// Resolves a path from `resources/js`. Paths that leave it, such as the ones to CSS files, resolve to nothing.
fn frontend_path(folder: &[String], path: &str) -> Option<Vec<String>> {
    let mut resolved = [segments("resources/js"), folder.to_vec()].concat();

    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                resolved.pop()?;
            }
            _ => resolved.push(segment.into()),
        }
    }

    resolved
        .strip_prefix(segments("resources/js").as_slice())
        .map(<[String]>::to_vec)
}

fn is_name(token: &str) -> bool {
    token.starts_with(|c: char| c.is_alphanumeric() || c == '_')
}

fn segments(path: &str) -> Vec<String> {
    path.split('/').map(String::from).collect()
}
