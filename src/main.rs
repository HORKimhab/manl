use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const SECTION_ORDER: &[&str] = &["1", "n", "l", "8", "3", "2", "5", "4", "9", "6", "7"];
const VERSION: &str = env!("CARGO_PKG_VERSION");
const ENGLISH: &str = "en";

#[derive(Debug, Default, PartialEq, Clone, Copy)]
enum Mode {
    #[default]
    Show,
    Path,
    List,
    Search,
    Edit,
    Langs,
    Help,
    Version,
}

#[derive(Debug, Default, PartialEq)]
struct Args {
    mode: Mode,
    langs: Vec<String>,
    section: Option<String>,
    names: Vec<String>,
    all: bool,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Page {
    lang: String,
    name: String,
    section: Option<String>,
    path: PathBuf,
}

impl Page {
    fn label(&self) -> String {
        match &self.section {
            Some(s) => format!("{}({})", self.name, s),
            None => self.name.clone(),
        }
    }
}

fn is_section(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_digit())
        && s.chars().all(|c| c.is_ascii_alphanumeric())
}

fn split_langs(s: &str) -> Vec<String> {
    s.split(':')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

fn locale_lang(value: &str) -> Option<String> {
    let base = value.split(['.', '@']).next().unwrap_or("");
    let lang = base.split(['_', '-']).next().unwrap_or("");
    match lang {
        "" | "C" | "POSIX" => None,
        l => Some(l.to_lowercase()),
    }
}

fn with_english(mut langs: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    langs.retain(|l| seen.insert(l.clone()));
    if !langs.iter().any(|l| l == ENGLISH) {
        langs.push(ENGLISH.to_string());
    }
    langs
}

fn default_langs() -> Vec<String> {
    if let Ok(v) = env::var("MANL_LANG") {
        let langs = split_langs(&v);
        if !langs.is_empty() {
            return with_english(langs);
        }
    }
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Some(l) = env::var(key).ok().as_deref().and_then(locale_lang) {
            return with_english(vec![l]);
        }
    }
    vec![ENGLISH.to_string()]
}

fn parse(argv: &[String], known_langs: &BTreeSet<String>) -> Result<Args, String> {
    let mut args = Args::default();
    let mut positional = Vec::new();
    let mut explicit_langs = Vec::new();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" => args.mode = Mode::Help,
            "-V" | "--version" => args.mode = Mode::Version,
            "-w" | "--where" | "--path" => args.mode = Mode::Path,
            "-l" | "--list" => args.mode = Mode::List,
            "-k" | "--search" | "--apropos" => args.mode = Mode::Search,
            "-e" | "--edit" => args.mode = Mode::Edit,
            "--langs" => args.mode = Mode::Langs,
            "-a" | "--all" => args.all = true,
            "-E" | "--english" => explicit_langs = vec![ENGLISH.to_string()],
            "-L" | "--lang" => {
                let v = it.next().ok_or("option -L requires a language, e.g. -L km")?;
                explicit_langs.extend(split_langs(v));
            }
            s if s.starts_with("--lang=") => explicit_langs.extend(split_langs(&s[7..])),
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option: {s}")),
            _ => positional.push(a.clone()),
        }
    }

    match args.mode {
        Mode::List => {
            if let Some(l) = positional.pop() {
                explicit_langs.push(l);
            }
        }
        Mode::Search => {
            if positional.is_empty() {
                return Err("-k requires a keyword, e.g. manl -k tunnel".into());
            }
            if positional.len() >= 2 {
                explicit_langs.push(positional.pop().unwrap());
            }
            args.names = positional;
        }
        Mode::Show | Mode::Path | Mode::Edit => {
            if positional.len() >= 2 && is_section(&positional[0]) {
                args.section = Some(positional.remove(0));
            }
            if positional.len() >= 2 {
                let last = positional.last().unwrap();
                if last == ENGLISH || known_langs.contains(last) {
                    explicit_langs.push(positional.pop().unwrap());
                }
            }
            if positional.is_empty() {
                return Err("what manual page do you want? e.g. manl ssh km".into());
            }
            args.names = positional;
        }
        Mode::Langs | Mode::Help | Mode::Version => {}
    }

    args.langs = if explicit_langs.is_empty() {
        Vec::new()
    } else if matches!(args.mode, Mode::List | Mode::Search | Mode::Edit) {
        explicit_langs
    } else {
        with_english(explicit_langs)
    };
    Ok(args)
}

fn data_home() -> Option<PathBuf> {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
}

fn roots() -> Vec<PathBuf> {
    let mut list = Vec::new();
    if let Ok(v) = env::var("MANL_PATH") {
        list.extend(v.split(':').filter(|s| !s.is_empty()).map(PathBuf::from));
    } else {
        if let Some(d) = data_home() {
            list.push(d.join("manl/pages"));
        }
        if let Some(prefix) = env::current_exe()
            .ok()
            .and_then(|e| e.canonicalize().ok())
            .and_then(|e| e.parent()?.parent().map(Path::to_path_buf))
        {
            list.push(prefix.join("share/manl/pages"));
        }
        list.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("pages"));
    }
    let mut seen = BTreeSet::new();
    list.retain(|p| seen.insert(p.canonicalize().unwrap_or_else(|_| p.clone())));
    list
}

fn existing_roots() -> Vec<PathBuf> {
    roots().into_iter().filter(|p| p.is_dir()).collect()
}

fn subdirs(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    v.sort();
    v
}

fn known_langs(roots: &[PathBuf]) -> BTreeSet<String> {
    roots
        .iter()
        .flat_map(|r| subdirs(r))
        .filter_map(|p| p.file_name()?.to_str().map(String::from))
        .collect()
}

fn md_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "md"))
        .collect();
    v.sort();
    v
}

fn pages_in(root: &Path, lang: &str) -> Vec<Page> {
    let base = root.join(lang);
    let mut out = Vec::new();
    let mut push = |path: PathBuf, section: Option<String>| {
        if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
            out.push(Page {
                lang: lang.to_string(),
                name: name.to_string(),
                section,
                path: path.clone(),
            });
        }
    };
    for f in md_files(&base) {
        push(f, None);
    }
    for d in subdirs(&base) {
        let dir_name = d.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if let Some(sec) = dir_name.strip_prefix("man") {
            for f in md_files(&d) {
                push(f, Some(sec.to_string()));
            }
        }
    }
    out
}

fn find(roots: &[PathBuf], lang: &str, name: &str, section: Option<&str>) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let file = format!("{name}.md");
    for root in roots {
        let base = root.join(lang);
        if !base.is_dir() {
            continue;
        }
        match section {
            Some(sec) => {
                let p = base.join(format!("man{sec}")).join(&file);
                if p.is_file() {
                    found.push(p);
                }
            }
            None => {
                for sec in SECTION_ORDER {
                    let p = base.join(format!("man{sec}")).join(&file);
                    if p.is_file() {
                        found.push(p);
                    }
                }
                for page in pages_in(root, lang) {
                    if page.name == name && !found.contains(&page.path) {
                        found.push(page.path);
                    }
                }
            }
        }
    }
    found
}

enum Resolved {
    Found(Vec<PathBuf>),
    System,
}

fn resolve(
    roots: &[PathBuf],
    langs: &[String],
    name: &str,
    section: Option<&str>,
    all: bool,
) -> Resolved {
    let mut collected = Vec::new();
    for lang in langs {
        let found = find(roots, lang, name, section);
        if lang == ENGLISH && collected.is_empty() && found.is_empty() {
            return Resolved::System;
        }
        collected.extend(found);
        if !collected.is_empty() && !all {
            collected.truncate(1);
            return Resolved::Found(collected);
        }
    }
    if collected.is_empty() {
        Resolved::System
    } else {
        Resolved::Found(collected)
    }
}

fn exit_from(code: Option<i32>) -> ExitCode {
    ExitCode::from(code.unwrap_or(1).clamp(1, 255) as u8)
}

fn system_man(extra: &[&str], section: Option<&str>, name: &str) -> ExitCode {
    let mut cmd = Command::new("man");
    cmd.args(extra);
    if let Some(s) = section {
        cmd.arg(s);
    }
    cmd.arg(name);
    match cmd.status() {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        Ok(s) => exit_from(s.code()),
        Err(e) => {
            eprintln!("manl: cannot run system man: {e}");
            ExitCode::from(1)
        }
    }
}

fn shell_run(command: &str, files: &[PathBuf]) -> io::Result<bool> {
    Command::new("sh")
        .arg("-c")
        .arg(format!("{command} \"$@\""))
        .arg("manl")
        .args(files)
        .status()
        .map(|s| s.success())
}

fn strip_frontmatter(text: &str) -> &str {
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return text;
    };
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        offset += line.len();
        if line.trim_end() == "---" {
            return rest[offset..].trim_start_matches(['\r', '\n']);
        }
    }
    text
}

fn pipe_to(command: &str, content: &[u8]) -> io::Result<bool> {
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(content);
    }
    Ok(child.wait()?.success())
}

fn display(files: &[PathBuf]) -> ExitCode {
    let mut content = String::new();
    for f in files {
        match fs::read_to_string(f) {
            Ok(text) => {
                if !content.is_empty() {
                    content.push('\n');
                }
                content.push_str(strip_frontmatter(&text));
            }
            Err(e) => {
                eprintln!("manl: {}: {e}", f.display());
                return ExitCode::from(1);
            }
        }
    }
    if !io::stdout().is_terminal() {
        let _ = io::stdout().lock().write_all(content.as_bytes());
        return ExitCode::SUCCESS;
    }
    let pager = env::var("MANL_PAGER")
        .or_else(|_| env::var("PAGER"))
        .ok()
        .filter(|p| !p.trim().is_empty())
        .unwrap_or_else(|| "less -R".to_string());
    match pipe_to(&pager, content.as_bytes()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("manl: cannot run pager '{pager}': {e}");
            ExitCode::from(1)
        }
    }
}

fn effective_langs(args: &Args) -> Vec<String> {
    if args.langs.is_empty() {
        default_langs()
    } else {
        args.langs.clone()
    }
}

fn cmd_show(args: &Args, roots: &[PathBuf]) -> ExitCode {
    let langs = effective_langs(args);
    let section = args.section.as_deref();
    let mut code = ExitCode::SUCCESS;
    for name in &args.names {
        code = match resolve(roots, &langs, name, section, args.all) {
            Resolved::Found(files) => display(&files),
            Resolved::System => {
                if langs.first().is_some_and(|l| l != ENGLISH) {
                    eprintln!(
                        "manl: no {} page for '{}', showing system man page",
                        langs[0], name
                    );
                }
                system_man(if args.all { &["-a"] } else { &[] }, section, name)
            }
        };
    }
    code
}

fn cmd_path(args: &Args, roots: &[PathBuf]) -> ExitCode {
    let langs = effective_langs(args);
    let section = args.section.as_deref();
    let mut code = ExitCode::SUCCESS;
    for name in &args.names {
        code = match resolve(roots, &langs, name, section, args.all) {
            Resolved::Found(files) => {
                for f in files {
                    println!("{}", f.display());
                }
                ExitCode::SUCCESS
            }
            Resolved::System => system_man(&["-w"], section, name),
        };
    }
    code
}

fn all_pages(roots: &[PathBuf], filter: &[String]) -> Vec<Page> {
    let langs: Vec<String> = if filter.is_empty() {
        known_langs(roots).into_iter().collect()
    } else {
        filter.to_vec()
    };
    let mut pages: Vec<Page> = roots
        .iter()
        .flat_map(|r| langs.iter().flat_map(move |l| pages_in(r, l)))
        .collect();
    pages.sort();
    pages.dedup_by(|a, b| a.lang == b.lang && a.name == b.name && a.section == b.section);
    pages
}

fn cmd_list(args: &Args, roots: &[PathBuf]) -> ExitCode {
    let pages = all_pages(roots, &args.langs);
    if pages.is_empty() {
        eprintln!("manl: no translated pages found");
        return ExitCode::from(1);
    }
    for p in pages {
        println!("{:<6} {}", p.lang, p.label());
    }
    ExitCode::SUCCESS
}

fn snippet(line: &str, max: usize) -> String {
    let t = line.trim();
    if t.chars().count() <= max {
        t.to_string()
    } else {
        format!("{}…", t.chars().take(max).collect::<String>())
    }
}

fn cmd_search(args: &Args, roots: &[PathBuf]) -> ExitCode {
    let needle = args.names.join(" ").to_lowercase();
    let mut hits = 0;
    for p in all_pages(roots, &args.langs) {
        let Ok(text) = fs::read_to_string(&p.path) else {
            continue;
        };
        let line = if p.name.to_lowercase().contains(&needle) {
            Some(String::new())
        } else {
            strip_frontmatter(&text)
                .lines()
                .find(|l| l.to_lowercase().contains(&needle))
                .map(|l| snippet(l, 70))
        };
        if let Some(line) = line {
            hits += 1;
            println!("{:<6} {:<16} {}", p.lang, p.label(), line);
        }
    }
    if hits == 0 {
        eprintln!("manl: nothing appropriate for '{needle}'");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn cmd_edit(args: &Args) -> ExitCode {
    let all_roots = roots();
    let lang = args
        .langs
        .first()
        .cloned()
        .or_else(|| default_langs().into_iter().find(|l| l != ENGLISH))
        .unwrap_or_else(|| ENGLISH.to_string());
    let Some(target_root) = all_roots
        .iter()
        .find(|r| r.is_dir())
        .or(all_roots.first())
    else {
        eprintln!("manl: no page directory configured (set MANL_PATH)");
        return ExitCode::from(1);
    };
    let editor = env::var("VISUAL")
        .or_else(|_| env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".to_string());
    let mut files = Vec::new();
    for name in &args.names {
        let existing = find(&all_roots, &lang, name, args.section.as_deref());
        let path = existing.into_iter().next().unwrap_or_else(|| {
            let sec = args.section.as_deref().unwrap_or("1");
            target_root
                .join(&lang)
                .join(format!("man{sec}"))
                .join(format!("{name}.md"))
        });
        if let Some(parent) = path.parent()
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!("manl: {}: {e}", parent.display());
            return ExitCode::from(1);
        }
        files.push(path);
    }
    match shell_run(&editor, &files) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("manl: cannot run editor '{editor}': {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_langs(roots: &[PathBuf]) -> ExitCode {
    for lang in known_langs(roots) {
        let count: usize = roots.iter().map(|r| pages_in(r, &lang).len()).sum();
        println!("{lang:<6} {count} page(s)");
    }
    println!("{ENGLISH:<6} system man");
    ExitCode::SUCCESS
}

fn help() -> String {
    format!(
        "manl {VERSION} - man pages in your language

USAGE:
    manl [section] <page> [lang]     show a page, e.g. manl ssh km
    manl -L <lang[:lang...]> <page>  choose language(s), e.g. manl -L km:fr ssh
    manl -E <page>                   force the English system man page
    manl -a <page> [lang]            show every matching page
    manl -w <page> [lang]            print the page path
    manl -l [lang]                   list translated pages
    manl -k <keyword> [lang]         search translated pages
    manl -e <page> [lang]            edit or create a translation
    manl --langs                     list installed languages
    manl -h | -V                     help | version

ENVIRONMENT:
    MANL_LANG    preferred languages, e.g. km:fr:en (default: from LANG)
    MANL_PATH    colon-separated page roots (<root>/<lang>/man<section>/<page>.md)
    MANL_PAGER   pager command (default: $PAGER or less -R)

Pages without a translation fall back to the system man command.
"
    )
}

fn main() -> ExitCode {
    let argv: Vec<String> = env::args().skip(1).collect();
    let roots = existing_roots();
    let args = match parse(&argv, &known_langs(&roots)) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("manl: {msg}\nTry 'manl -h' for more information.");
            return ExitCode::from(1);
        }
    };
    match args.mode {
        Mode::Help => {
            print!("{}", help());
            ExitCode::SUCCESS
        }
        Mode::Version => {
            println!("manl {VERSION}");
            ExitCode::SUCCESS
        }
        Mode::Show => cmd_show(&args, &roots),
        Mode::Path => cmd_path(&args, &roots),
        Mode::List => cmd_list(&args, &roots),
        Mode::Search => cmd_search(&args, &roots),
        Mode::Edit => cmd_edit(&args),
        Mode::Langs => cmd_langs(&roots),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn known() -> BTreeSet<String> {
        ["km", "fr"].iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn trailing_lang_is_detected() {
        let a = parse(&s(&["ssh", "km"]), &known()).unwrap();
        assert_eq!(a.names, s(&["ssh"]));
        assert_eq!(a.langs, s(&["km", "en"]));
    }

    #[test]
    fn unknown_trailing_word_is_a_page() {
        let a = parse(&s(&["ssh", "scp"]), &known()).unwrap();
        assert_eq!(a.names, s(&["ssh", "scp"]));
        assert!(a.langs.is_empty());
    }

    #[test]
    fn section_and_lang() {
        let a = parse(&s(&["5", "ssh_config", "fr"]), &known()).unwrap();
        assert_eq!(a.section.as_deref(), Some("5"));
        assert_eq!(a.names, s(&["ssh_config"]));
        assert_eq!(a.langs, s(&["fr", "en"]));
    }

    #[test]
    fn lang_flag_with_chain() {
        let a = parse(&s(&["-L", "km:fr", "ssh"]), &known()).unwrap();
        assert_eq!(a.langs, s(&["km", "fr", "en"]));
    }

    #[test]
    fn english_flag() {
        let a = parse(&s(&["-E", "ssh"]), &known()).unwrap();
        assert_eq!(a.langs, s(&["en"]));
    }

    #[test]
    fn search_with_lang() {
        let a = parse(&s(&["-k", "tunnel", "km"]), &known()).unwrap();
        assert_eq!(a.mode, Mode::Search);
        assert_eq!(a.names, s(&["tunnel"]));
        assert_eq!(a.langs, s(&["km"]));
    }

    #[test]
    fn invalid_input_is_error() {
        assert!(parse(&s(&[]), &known()).is_err());
        assert!(parse(&s(&["-x", "ssh"]), &known()).is_err());
        assert!(parse(&s(&["-L"]), &known()).is_err());
    }

    #[test]
    fn locale_parsing() {
        assert_eq!(locale_lang("km_KH.UTF-8").as_deref(), Some("km"));
        assert_eq!(locale_lang("en_US.UTF-8").as_deref(), Some("en"));
        assert_eq!(locale_lang("zh-Hant").as_deref(), Some("zh"));
        assert_eq!(locale_lang("C.UTF-8"), None);
        assert_eq!(locale_lang("POSIX"), None);
    }

    #[test]
    fn frontmatter_is_stripped() {
        assert_eq!(strip_frontmatter("---\nsource: man ssh\n---\n\n# ssh\n"), "# ssh\n");
        assert_eq!(strip_frontmatter("# ssh\n---\n"), "# ssh\n---\n");
        assert_eq!(strip_frontmatter("---\nunclosed\n"), "---\nunclosed\n");
    }

    #[test]
    fn resolves_sectioned_and_flat_pages() {
        let dir = env::temp_dir().join(format!("manl-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("km/man1")).unwrap();
        fs::write(dir.join("km/man1/ssh.md"), "ssh km").unwrap();
        fs::write(dir.join("km/git.md"), "git km").unwrap();
        let roots = vec![dir.clone()];
        let langs = s(&["km", "en"]);
        assert!(matches!(
            resolve(&roots, &langs, "ssh", None, false),
            Resolved::Found(f) if f.len() == 1
        ));
        assert!(matches!(resolve(&roots, &langs, "git", None, false), Resolved::Found(_)));
        assert!(matches!(resolve(&roots, &langs, "ssh", Some("5"), false), Resolved::System));
        assert!(matches!(resolve(&roots, &langs, "ls", None, false), Resolved::System));
        assert_eq!(known_langs(&roots), ["km".to_string()].into_iter().collect());
        fs::remove_dir_all(&dir).unwrap();
    }
}
