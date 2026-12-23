use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::{RegexSet, bytes};

use crate::models::SecurityEventKind;

const MAX_EXCERPT_CHARS: usize = 200;

const MIN_TOKEN_SEGMENT_LEN: usize = 24;

const MAX_UPLOAD_SCAN_BYTES: usize = 8 * 1024;

const PROBE_PREFIXES: &[&str] = &[
    "/.env",
    "/.git",
    "/.svn",
    "/.hg",
    "/.ds_store",
    "/.aws",
    "/.ssh",
    "/wp-login.php",
    "/wp-admin",
    "/wp-content",
    "/wp-includes",
    "/xmlrpc.php",
    "/phpmyadmin",
    "/pma",
    "/adminer",
    "/vendor/phpunit",
    "/cgi-bin",
    "/server-status",
    "/actuator",
    "/boaform",
    "/hnap1",
];

const PROBE_EXTENSIONS: &[&str] = &[".php", ".asp", ".aspx", ".jsp", ".cgi", ".sql", ".bak"];

const SCANNERS: &[&str] = &[
    "sqlmap",
    "nikto",
    "nuclei",
    "acunetix",
    "wpscan",
    "masscan",
    "zgrab",
    "dirbuster",
    "gobuster",
    "ffuf",
    "nmap",
    "netsparker",
    "openvas",
    "w3af",
    "arachni",
    "whatweb",
    "jaeles",
];

static TEMPLATE_INJECTION: LazyLock<RegexSet> = LazyLock::new(|| {
    patterns(&[
        r"\$\{jndi:",
        r"\$\{\$\{",
        r"\{\{\s*\d+\s*\*\s*\d+\s*\}\}",
        r"\$\{\s*\d+\s*\*\s*\d+\s*\}",
        r"#\{\s*\d+\s*\*",
        r"<%=",
    ])
});

static COMMAND_INJECTION: LazyLock<RegexSet> = LazyLock::new(|| {
    patterns(&[
        r"[;|&]\s*(?:cat|ls|id|whoami|uname|wget|curl|nc|bash|sh|ping)(?:$| |/)",
        r"\$\((?:cat|id|whoami|wget|curl|uname)\b",
        r"`(?:cat|id|whoami|uname|wget|curl)\b[^`]*`",
    ])
});

static SQLI: LazyLock<RegexSet> = LazyLock::new(|| {
    patterns(&[
        r"\bunion (?:all )?select\b",
        r#"['"]\s*(?:or|and)(?:\s*['"][^'"=]{0,20}['"]\s*=\s*['"]|\s+\d+\s*=\s*\d+)"#,
        r"\bor 1=1\b",
        r"(?:sleep|pg_sleep|benchmark)\s*\(",
        r"waitfor delay",
        r"information_schema",
        r";\s*(?:drop|delete|insert|update|truncate) ",
        r"xp_cmdshell",
        // A SQL comment needs a following space or the end, which spares values such as "#fff".
        r#"['"]\)?\s*(?:--|#)(?:\s|$)"#,
        r"(?:extractvalue|updatexml)\s*\(",
    ])
});

static PATH_TRAVERSAL: LazyLock<RegexSet> = LazyLock::new(|| {
    patterns(&[
        r"\.\./",
        r"\.\.\\",
        r"/etc/passwd",
        r"/etc/shadow",
        r"\bwin\.ini\b",
        r"\bboot\.ini\b",
        r"/proc/self/",
    ])
});

static XSS: LazyLock<RegexSet> = LazyLock::new(|| {
    patterns(&[
        r"<script",
        r"javascript:",
        r#"<(?:svg|img|body|iframe|details)[^>]*[\s/"']on\w+\s*="#,
        r"<iframe",
        r"document\.cookie",
        r"\son(?:error|load)\s*=",
    ])
});

// ASCII mode, so a word boundary still works beside bytes that are not UTF-8.
static UPLOAD_MARKERS: LazyLock<Vec<(bytes::Regex, &str)>> = LazyLock::new(|| {
    [
        (r"<\?php", "php_tag"),
        (r"<\?=", "php_short_echo_tag"),
        (r"<%@", "server_page_directive"),
        (r"<script", "script_tag"),
        (r#"\beval\s*\(\s*["'$]"#, "eval_call"),
        (r#"\bbase64_decode\s*\(\s*["'$]"#, "base64_decode_call"),
        (r#"\bsystem\s*\(\s*["'$]"#, "system_call"),
        (r#"\bpassthru\s*\(\s*["'$]"#, "passthru_call"),
        (r#"\bshell_exec\s*\(\s*["'$]"#, "shell_exec_call"),
    ]
    .into_iter()
    .map(|(pattern, name)| {
        let marker = bytes::Regex::new(&format!("(?-u){pattern}")).expect("upload marker patterns are valid");
        (marker, name)
    })
    .collect()
});

fn patterns(patterns: &[&str]) -> RegexSet {
    RegexSet::new(patterns).expect("attack signature patterns are valid")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    Path,
    Query,
    UserAgent,
    Referer,
}

impl Location {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Path => "path",
            Self::Query => "query",
            Self::UserAgent => "user_agent",
            Self::Referer => "referer",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detection {
    pub kind: SecurityEventKind,
    pub location: Location,
    pub matches: Vec<SecurityEventKind>,
    pub excerpt: String,
}

struct Rule {
    kind: SecurityEventKind,
    locations: &'static [Location],
    matches: fn(&str) -> bool,
}

// Ordered by priority: the first matching rule names the detection.
const RULES: &[Rule] = &[
    Rule {
        kind: SecurityEventKind::AttackTemplateInjection,
        locations: &[Location::Path, Location::Query, Location::UserAgent, Location::Referer],
        matches: |value| TEMPLATE_INJECTION.is_match(value),
    },
    Rule {
        kind: SecurityEventKind::AttackCommandInjection,
        locations: &[Location::Path, Location::Query],
        matches: |value| COMMAND_INJECTION.is_match(value),
    },
    Rule {
        kind: SecurityEventKind::AttackSqli,
        locations: &[Location::Path, Location::Query],
        matches: |value| SQLI.is_match(value),
    },
    Rule {
        kind: SecurityEventKind::AttackPathTraversal,
        locations: &[Location::Path, Location::Query],
        matches: |value| PATH_TRAVERSAL.is_match(value),
    },
    Rule {
        kind: SecurityEventKind::AttackXss,
        locations: &[Location::Path, Location::Query],
        matches: |value| XSS.is_match(value),
    },
    Rule {
        kind: SecurityEventKind::AttackProbe,
        locations: &[Location::Path],
        matches: is_probe,
    },
    Rule {
        kind: SecurityEventKind::AttackScanner,
        locations: &[Location::UserAgent],
        matches: |value| SCANNERS.iter().any(|scanner| value.contains(scanner)),
    },
];

struct Input<'a> {
    location: Location,
    original: &'a str,
    normalized: String,
}

impl<'a> Input<'a> {
    fn new(location: Location, original: &'a str) -> Self {
        Self {
            location,
            original,
            normalized: normalize(location, original),
        }
    }
}

pub fn inspect(path: &str, query: Option<&str>, user_agent: Option<&str>, referer: Option<&str>) -> Option<Detection> {
    let mut inputs = vec![Input::new(Location::Path, path)];

    for parameter in query.unwrap_or_default().split('&') {
        match parameter.split_once('=') {
            // The whole parameter is tried after its value, for payloads in the name or with no name at all.
            Some((_, value)) => {
                inputs.push(Input::new(Location::Query, value));
                inputs.push(Input::new(Location::Query, parameter));
            }
            None => inputs.push(Input::new(Location::Query, parameter)),
        }
    }

    inputs.extend(user_agent.map(|value| Input::new(Location::UserAgent, value)));
    inputs.extend(referer.map(|value| Input::new(Location::Referer, value)));

    let mut matches = Vec::new();
    let mut first = None;

    for rule in RULES {
        let offending = inputs
            .iter()
            .find(|input| rule.locations.contains(&input.location) && (rule.matches)(&input.normalized));

        if let Some(input) = offending {
            matches.push(rule.kind);
            first.get_or_insert((rule.kind, input));
        }
    }

    let (kind, input) = first?;

    // Redacting before truncating, so a token cut short by the limit cannot slip through.
    let excerpt = match input.location {
        Location::Path => redact_path(input.original),
        _ => input.original.to_owned(),
    };

    Some(Detection {
        kind,
        location: input.location,
        matches,
        excerpt: excerpt.chars().take(MAX_EXCERPT_CHARS).collect(),
    })
}

/// Hides path segments that look like secrets, such as password reset tokens. Attack payloads
/// carry other characters, so they stay readable.
pub fn redact_path(path: &str) -> String {
    path.split('/')
        .map(|segment| {
            let token_like = segment.len() >= MIN_TOKEN_SEGMENT_LEN
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');

            if token_like { "{redacted}" } else { segment }
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub fn inspect_upload(bytes: &[u8]) -> Option<&'static str> {
    let head = bytes[..bytes.len().min(MAX_UPLOAD_SCAN_BYTES)].to_ascii_lowercase();

    // "MZ" alone also starts ordinary text; a real executable header carries NUL bytes.
    if bytes.starts_with(b"MZ") && head.contains(&0) {
        return Some("windows_executable");
    }

    if bytes.starts_with(b"\x7fELF") {
        return Some("elf_binary");
    }

    if bytes.starts_with(b"#!/") {
        return Some("shebang");
    }

    UPLOAD_MARKERS
        .iter()
        .find(|(marker, _)| marker.is_match(&head))
        .map(|(_, name)| *name)
}

fn normalize(location: Location, value: &str) -> String {
    let mut decoded = value.to_owned();

    for _ in 0..2 {
        decoded = percent_decode_str(&decoded).decode_utf8_lossy().into_owned();
    }

    if location == Location::Query {
        decoded = decoded.replace('+', " ");
    }

    let lowered = decoded.to_lowercase().replace("/**/", " ");
    let mut collapsed = String::with_capacity(lowered.len());
    let mut in_whitespace = false;

    for character in lowered.chars() {
        if !character.is_whitespace() {
            collapsed.push(character);
        } else if !in_whitespace {
            collapsed.push(' ');
        }

        in_whitespace = character.is_whitespace();
    }

    collapsed
}

fn is_probe(path: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or_default();

    PROBE_PREFIXES.iter().any(|prefix| {
        path.strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '.']))
    }) || PROBE_EXTENSIONS.iter().any(|extension| file.ends_with(extension))
}
