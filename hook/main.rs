use std::{collections::BTreeSet, env, fs, io::{Read, Write}, process::*};

#[path = "../reader/main.rs"]
mod reader;
use reader::Page;

type Res<T> = Result<T, String>;
const BASES: [&str; 2] = ["public", "private"];

#[derive(Clone)]
struct Proposal { number: u32, open: bool, merged: bool, head: String, base: String, title: String }

fn run(program: &str, args: &[&str], input: &str, vars: &[(&str, &str)]) -> Res<String> {
    let mut c = Command::new(program).args(args).envs(vars.iter().copied()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("{program}: {e}"))?;
    c.stdin.take().unwrap().write_all(input.as_bytes()).ok();
    let o = c.wait_with_output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).into()) } else { Err(format!("{program} {}: {}", args.first().unwrap_or(&""), String::from_utf8_lossy(&o.stderr).trim())) }
}
fn git(args: &[&str]) -> Res<String> { run("git", args, "", &[]).map(|s| s.trim_end().to_string()) }

fn base() -> Res<&'static str> {
    let count = |r: String| git(&["rev-list", "--count", &r]).ok()?.parse::<u32>().ok();
    BASES.into_iter().filter_map(|b| Some((count(format!("origin/{b}..HEAD"))?, count(format!("HEAD..origin/{b}"))?, b))).min().map(|m| m.2).ok_or("no base branch".into())
}
fn folders(changed: &str) -> BTreeSet<String> {
    changed.lines().filter_map(|p| p.strip_suffix("AGENTS.md").or(p.strip_suffix("README.md"))).filter(|p| p.is_empty() || p.ends_with('/')).map(|p| p.trim_end_matches('/').to_string()).collect()
}
fn only(changed: &str) -> Res<Option<String>> {
    let f = folders(changed);
    if f.len() > 1 { return Err(format!("one commit is about one word, and this one changes {}", f.into_iter().collect::<Vec<_>>().join(", "))) }
    Ok(f.into_iter().next())
}
fn page_of(folder: &str, name: &str) -> String { if folder.is_empty() { name.into() } else { format!("{folder}/{name}") } }

fn remark(line: &str) -> bool { let sign = ["/"; 2].concat(); line.trim_start().starts_with(&sign) || line.contains(&format!(" {sign}")) || line.contains(&["/", "*"].concat()) || line.contains(&["<!", "--"].concat()) }
fn known(text: &str, folder: &str) -> Res<String> {
    let page = Page::read(text).ok_or("a block begins with neither an outside page nor the link to a word")?;
    if page.word != folder { return Err(format!("the first word is {} and not {folder}", page.word)) } if page.meaning.is_empty() { return Err("the definition is missing".into()) }
    if let Some(l) = text.lines().find(|l| remark(l)) { return Err(format!("a comment: {l}")) } Ok(page.write())
}
fn private(text: &str) -> Option<String> {
    text.split(|c: char| c.is_whitespace() || "()<>\"'`,;".contains(c)).find(|w| {
        let mail = w.split_once('@').map_or(false, |(a, b)| !a.is_empty() && !a.contains('/') && b.trim_end_matches('.').contains('.') && b.starts_with(|c: char| c.is_ascii_alphanumeric()));
        mail || ["/Users/", "/home/"].iter().any(|p| w.starts_with(p) && w.len() > p.len())
    }).map(String::from)
}

fn before() -> Res<()> {
    let changed = git(&["diff", "--cached", "--name-only", "--diff-filter=ACMRT"])?;
    let public = base()? == "public";
    if public { for f in changed.lines() { if [".rs", ".wgsl", ".md"].iter().any(|e| f.ends_with(e)) { if let Some(l) = git(&["show", &format!(":{f}")])?.lines().find(|l| remark(l)) { return Err(format!("{f} has a comment: {l}")) } } if let Some(w) = private(&git(&["show", &format!(":{f}")])?) { return Err(format!("{f} holds something private: {w}")) } } }
    let Some(x) = only(&changed)? else { return Ok(()) };
    if x.is_empty() { return Ok(()) }
    let (page, twin) = (format!("{x}/AGENTS.md"), format!("{x}/README.md"));
    let text = run("git", &["show", &format!(":{page}")], "", &[])?; let text = if public { known(&text, &x).map_err(|e| format!("{page}: {e}"))? } else { text };
    let blob = run("git", &["hash-object", "-w", "--stdin"], &text, &[])?; let blob = blob.trim();
    git(&["update-index", "--add", "--cacheinfo", &format!("100644,{blob},{page}")])?;
    git(&["update-index", "--add", "--cacheinfo", &format!("100644,{blob},{twin}")])?;
    fs::remove_file(&twin).ok();
    for f in [&page, &twin] { fs::write(f, &text).map_err(|e| e.to_string())? } Ok(())
}

fn files(commit: &str, folder: &str) -> Vec<(String, String)> {
    let mut a = vec!["ls-tree", commit]; let dir = format!("{folder}/"); if !folder.is_empty() { a.push(&dir) }
    git(&a).unwrap_or_default().lines().filter(|l| !l.starts_with("040000")).filter_map(|l| l.split_once('\t')).map(|(h, p)| (h.into(), p.into())).collect()
}
fn copy(commit: &str, tree: &str, parent: &str, folder: &str, from: &str) -> Res<String> {
    let index = format!("{}/hook-{}", git(&["rev-parse", "--absolute-git-dir"])?, id()); let vars = [("GIT_INDEX_FILE", index.as_str())];
    let zero = "0".repeat(git(&["rev-parse", "HEAD"])?.len());
    let lines: String = files(tree, folder).iter().map(|(_, p)| format!("0 {zero}\t{p}\n")).chain(files(from, folder).iter().map(|(h, p)| format!("{h}\t{p}\n"))).collect();
    let made = run("git", &["read-tree", tree], "", &vars).and_then(|_| run("git", &["update-index", "--index-info"], &lines, &vars)).and_then(|_| run("git", &["write-tree"], "", &vars));
    fs::remove_file(&index).ok(); let made = made?;
    let of = |f: &str| git(&["log", "-1", &format!("--format={f}"), commit]); let (n, m, d) = (of("%an")?, of("%ae")?, of("%aI")?);
    let mut a = vec!["commit-tree", made.trim(), "-p", parent]; if git(&["config", "--type=bool", "commit.gpgsign"]).as_deref() == Ok("true") { a.push("-S") }
    run("git", &a, &of("%B")?, &[("GIT_AUTHOR_NAME", &n), ("GIT_AUTHOR_EMAIL", &m), ("GIT_AUTHOR_DATE", &d)]).map(|s| s.trim().into())
}
fn push(commit: &str, branch: &str, old: &str) -> Res<()> { git(&["push", "-q", "--no-verify", &format!("--force-with-lease=refs/heads/{branch}:{old}"), "origin", &format!("{commit}:refs/heads/{branch}")]).map(|_| ()) }
fn tip(branch: &str) -> String { git(&["rev-parse", "-q", "--verify", &format!("refs/remotes/origin/{branch}")]).unwrap_or_default() }

fn proposals(repo: &str) -> Res<Vec<Proposal>> {
    let q = ".[]|[.number,.state,(.merged_at!=null),.head.ref,.base.ref,.title]|@tsv";
    Ok(run("gh", &["api", "--paginate", &format!("{repo}/pulls?state=all&per_page=100"), "--jq", q], "", &[])?.lines().filter_map(|l| { let v: Vec<&str> = l.split('\t').collect();
        Some(Proposal { number: v.first()?.parse().ok()?, open: *v.get(1)? == "open", merged: *v.get(2)? == "true", head: v.get(3)?.to_string(), base: v.get(4)?.to_string(), title: v.get(5)?.to_string() }) }).collect())
}
fn root<'a>(all: &'a [Proposal], p: &'a Proposal) -> &'a str { let mut b = &p.base; for _ in 0..all.len() { match all.iter().find(|q| q.open && &q.head == b) { Some(q) => b = &q.base, None => break } } b }
fn described(text: &str, all: &[Proposal], at: &str, url: &str) -> String {
    let find = |w: &str| all.iter().filter(|p| p.open || p.merged).filter_map(|p| { let t = p.title.strip_suffix("/AGENTS.md").unwrap_or(&p.title); let near = if t == w { 2 } else if t.rsplit('/').next() == Some(w) { 0 } else { return None }; Some((near + (root(all, p) == at) as u32, p.number)) }).max().map(|m| m.1);
    let mut out = String::new(); let mut rest = text;
    while let Some(i) = rest.find("](/") { let Some(j) = rest[i..].find(')') else { break }; let w = &rest[i + 3..i + j]; let open = rest[..i].rfind('[').unwrap_or(0);
        out += &rest[..open]; let name = &rest[open + 1..i]; match find(w) { Some(n) => out += &format!("[{name}]({url}/{n})"), None => out += name } rest = &rest[i + j + 1..]; }
    out + rest
}

fn after() -> Res<()> {
    let dir = git(&["rev-parse", "--absolute-git-dir"])?;
    if ["rebase-merge", "rebase-apply", "CHERRY_PICK_HEAD", "MERGE_HEAD"].iter().any(|f| fs::metadata(format!("{dir}/{f}")).is_ok()) { return Ok(()) }
    let Some(x) = only(&git(&["diff-tree", "--root", "--no-commit-id", "--name-only", "--diff-filter=ACMRT", "-r", "HEAD"])?)? else { return Ok(()) };
    let title = if x.is_empty() { "agent" } else { &x }; let below = git(&["rev-parse", "HEAD^"])?; let head = git(&["rev-parse", "HEAD"])?;
    git(&["fetch", "-q", "origin"])?; let at = base()?; let (repo, url) = place()?;
    propose(&head, &below, title, &x, at, &repo, &url, proposals(&repo)?)
}
fn place() -> Res<(String, String)> {
    let remote = git(&["remote", "get-url", "origin"])?; let name = remote.trim_end_matches(".git").rsplitn(3, ['/', ':']).take(2).collect::<Vec<_>>(); let repo = format!("repos/{}/{}", name[1], name[0]); let url = format!("https://github.com/{}/{}/pull", name[1], name[0]);
    Ok((repo, url))
}
fn propose(head: &str, below: &str, title: &str, x: &str, at: &str, repo: &str, url: &str, mut all: Vec<Proposal>) -> Res<()> {
    let head = head.to_string(); let text = git(&["show", &format!("{head}:{}", page_of(x, "AGENTS.md"))])? + "\n";
    let number = if let Some(p) = all.iter().filter(|p| p.open && p.title == title && root(&all, p) == at).max_by_key(|p| p.number) {
        let old = tip(&p.head); let new = if below == old { head } else if files(&old, x) == files(&head, x) { old.clone() } else { copy(&head, &old, &old, x, &head)? };
        if new != old { push(&new, &p.head, &old)?;
            let mut moved = vec![(p.head.clone(), old, new)];
            while let Some((b, was, is)) = moved.pop() { for q in all.iter().filter(|q| q.open && q.base == b) { let top = tip(&q.head); let mut on = is.clone();
                for c in git(&["rev-list", "--reverse", &format!("{was}..{top}")])?.lines() { on = copy(c, c, &on, x, &is)?; }
                push(&on, &q.head, &top)?; moved.push((q.head.clone(), top, on)); } } }
        p.number
    } else {
        let under = all.iter().find(|p| p.open && tip(&p.head) == below && root(&all, p) == at).map(|p| p.head.clone()); let stand = tip(at);
        let new = if under.is_some() || below == stand { head } else { copy(&head, &stand, &stand, x, &head)? }; let under = under.unwrap_or(at.into());
        let branch = format!("page/{}/{}", title, &new[..8]); push(&new, &branch, "")?;
        let n = run("gh", &["api", "-X", "POST", &format!("{repo}/pulls"), "-f", &format!("title={title}"), "-f", &format!("head={branch}"), "-f", &format!("base={under}"), "--jq", ".number"], "", &[])?.trim().parse().map_err(|_| "no number")?;
        all.push(Proposal { number: n, open: true, merged: false, head: branch, base: under, title: title.into() }); n
    };
    run("gh", &["api", "-X", "PATCH", &format!("{repo}/pulls/{number}"), "-F", "body=@-", "--silent"], &described(&text, &all, at, url), &[])?;
    eprintln!("[{title}]({url}/{number})"); Ok(())
}

fn reply(under: Option<String>) -> Res<()> {
    let mut said = String::new(); std::io::stdin().read_to_string(&mut said).map_err(|e| e.to_string())?;
    git(&["fetch", "-q", "origin"])?; let (repo, url) = place()?; let mut all = proposals(&repo)?; let at = BASES[0]; let mut under = under;
    let open = |all: &[Proposal], w: &str| all.iter().filter(|p| p.open && p.title == w && root(all, p) == at).max_by_key(|p| p.number).map(|p| tip(&p.head));
    let paths: BTreeSet<String> = git(&["ls-tree", "-r", "--name-only", &tip(at)])?.lines().filter_map(|p| p.strip_suffix("/AGENTS.md")).map(String::from).chain(all.iter().filter(|p| p.open && root(&all, p) == at).map(|p| p.title.clone())).collect();
    let load = |w: &str| Page::read(&git(&["show", &format!("{}:{w}/AGENTS.md", open(&all, w).unwrap_or(tip(at)))]).ok()?);
    let reading = reader::read(&said, &paths.into_iter().collect::<Vec<_>>(), &load); if reading.pages.is_empty() { return Ok(()) }
    for (page, why) in &reading.pages { let text = page.write(); known(&text, &page.word).and(private(&(text + why)).map_or(Ok(()), |w| Err(format!("something private: {w}")))).map_err(|e| format!("refused: {}: {e}", page.word))? }
    for (page, why) in reading.pages {
        let x = page.word.as_str(); let below = match (open(&all, x), &under) { (Some(t), _) => t, (None, Some(u)) => open(&all, u).ok_or(format!("no open proposal for {u}"))?, _ => tip(at) };
        let index = format!("{}/hook-{}", git(&["rev-parse", "--absolute-git-dir"])?, id()); let vars = [("GIT_INDEX_FILE", index.as_str())];
        let blob = run("git", &["hash-object", "-w", "--stdin"], &page.write(), &[])?; let names: String = ["AGENTS.md", "README.md"].iter().map(|n| format!("100644 {}\t{x}/{n}\n", blob.trim())).collect();
        let made = run("git", &["read-tree", &below], "", &vars).and_then(|_| run("git", &["update-index", "--index-info"], &names, &vars)).and_then(|_| run("git", &["write-tree"], "", &vars));
        fs::remove_file(&index).ok(); let made = made?;
        let mut a = vec!["commit-tree", made.trim(), "-p", &below]; if git(&["config", "--type=bool", "commit.gpgsign"]).as_deref() == Ok("true") { a.push("-S") }
        let head = if made.trim() == git(&["rev-parse", &format!("{below}^{{tree}}")])? { below.clone() } else { run("git", &a, if why.is_empty() { x } else { &why }, &[])?.trim().into() };
        propose(&head, &below, x, x, at, &repo, &url, all.clone())?; git(&["fetch", "-q", "origin"])?; all = proposals(&repo)?; under = Some(x.into());
    }
    for s in reading.rest { eprintln!("not read: {s}") } Ok(())
}

fn main() {
    let done = match env::args().nth(1).as_deref() { Some("pre-commit") => before().map_err(|e| format!("refused: {e}")), Some("reply") => reply(env::args().nth(2)), Some("post-commit") => after().map_err(|e| format!("not proposed: {e}. To try again: git hook run post-commit")), _ => Err("reply, pre-commit or post-commit".into()) };
    if let Err(e) = done { eprintln!("{e}"); exit(if e.starts_with("refused") { 2 } else { 1 }) }
}
