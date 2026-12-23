use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::RegexSet;

use crate::models::SecurityEventKind;

const MAX_EXCERPT_CHARS: usize = 200;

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

const UPLOAD_MAGIC: &[(&[u8], &str)] = &[
    (b"MZ", "windows_executable"),
    (b"\x7fELF", "elf_binary"),
    (b"#!/", "shebang"),
];

const UPLOAD_MARKERS: &[(&[u8], &str)] = &[
    (b"<?php", "php_tag"),
    (b"<?=", "php_short_echo_tag"),
    (b"<%@", "server_page_directive"),
    (b"<script", "script_tag"),
    (b"eval(", "eval_call"),
    (b"base64_decode(", "base64_decode_call"),
    (b"system(", "system_call"),
    (b"passthru(", "passthru_call"),
    (b"shell_exec(", "shell_exec_call"),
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

    Some(Detection {
        kind,
        location: input.location,
        matches,
        excerpt: input.original.chars().take(MAX_EXCERPT_CHARS).collect(),
    })
}

pub fn inspect_upload(bytes: &[u8]) -> Option<&'static str> {
    let head = bytes[..bytes.len().min(MAX_UPLOAD_SCAN_BYTES)].to_ascii_lowercase();

    if let Some((_, name)) = UPLOAD_MAGIC.iter().find(|(magic, _)| bytes.starts_with(magic)) {
        return Some(name);
    }

    UPLOAD_MARKERS
        .iter()
        .find(|(marker, _)| head.windows(marker.len()).any(|window| window == *marker))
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

    PROBE_PREFIXES.iter().any(|prefix| path.starts_with(prefix))
        || PROBE_EXTENSIONS.iter().any(|extension| file.ends_with(extension))
}
