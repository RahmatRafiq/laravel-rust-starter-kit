use app::models::SecurityEventKind as Kind;
use app::support::attack_signatures::{Location, inspect, inspect_upload};
use laravel::testing::prelude::*;

const CHROME: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";

fn kind_of(path: &str, query: Option<&str>, user_agent: Option<&str>) -> Option<(Kind, Location)> {
    inspect(path, query, user_agent, None).map(|detection| (detection.kind, detection.location))
}

#[laravel::test]
async fn each_rule_detects_its_payloads(_app: Application) -> laravel::Result<()> {
    for path in [
        "/.env",
        "/.git/config",
        "/shell.php",
        "/wp-login.php",
        "/db/backup.SQL",
        "/%2eenv",
    ] {
        assert_eq!(
            kind_of(path, None, None),
            Some((Kind::AttackProbe, Location::Path)),
            "{path}"
        );
    }

    for (query, kind) in [
        ("id=1' union select null--", Kind::AttackSqli),
        ("id=1%27%20UNION/**/ALL%20SELECT%201", Kind::AttackSqli),
        ("q=%2527%2520or%25201%253D1", Kind::AttackSqli),
        ("q='+or+'1'='1", Kind::AttackSqli),
        (r#"q=" or ""=""#, Kind::AttackSqli),
        ("user=admin'--", Kind::AttackSqli),
        ("id=1;drop table users", Kind::AttackSqli),
        ("id=sleep(5)", Kind::AttackSqli),
        ("q=<script>alert(1)</script>", Kind::AttackXss),
        ("q=<svg/onload=alert(1)>", Kind::AttackXss),
        ("next=javascript:alert(1)", Kind::AttackXss),
        ("file=../../etc/passwd", Kind::AttackPathTraversal),
        ("file=..%5C..%5Cwin.ini", Kind::AttackPathTraversal),
        ("host=127.0.0.1;cat /etc/passwd", Kind::AttackCommandInjection),
        ("host=$(whoami)", Kind::AttackCommandInjection),
        ("host=`id`", Kind::AttackCommandInjection),
        ("name={{7*7}}", Kind::AttackTemplateInjection),
        ("name=%24%7B7*7%7D", Kind::AttackTemplateInjection),
        ("<script>alert(1)</script>", Kind::AttackXss),
    ] {
        assert_eq!(
            kind_of("/download", Some(query), None),
            Some((kind, Location::Query)),
            "{query}"
        );
    }

    assert_eq!(
        kind_of("/", None, Some("${jndi:ldap://x/a}")),
        Some((Kind::AttackTemplateInjection, Location::UserAgent))
    );
    assert_eq!(
        kind_of("/", None, Some("sqlmap/1.7")),
        Some((Kind::AttackScanner, Location::UserAgent))
    );

    let referer = inspect("/", None, None, Some("http://x/${jndi:ldap://x/a}")).expect("referer detected");
    assert_eq!(referer.location, Location::Referer);
    assert_eq!(referer.location.as_str(), "referer");

    Ok(())
}

#[laravel::test]
async fn the_first_rule_wins_and_every_match_is_listed(_app: Application) -> laravel::Result<()> {
    let detection = inspect("/", Some("q=${jndi:x} union select"), Some("nikto"), None).expect("detected");

    assert_eq!(detection.kind, Kind::AttackTemplateInjection);
    assert_eq!(
        detection.matches,
        [Kind::AttackTemplateInjection, Kind::AttackSqli, Kind::AttackScanner]
    );

    Ok(())
}

#[laravel::test]
async fn the_excerpt_holds_only_the_offending_original_value(_app: Application) -> laravel::Result<()> {
    let detection = inspect("/", Some("token=abc123&q=%3Cscript%3E&page=2"), None, None).expect("detected");
    assert_eq!(detection.excerpt, "%3Cscript%3E");

    let long = format!("q=<script>{}", "é".repeat(400));
    let detection = inspect("/", Some(&long), None, None).expect("detected");
    assert_eq!(detection.excerpt, format!("<script>{}", "é".repeat(192)));

    Ok(())
}

#[laravel::test]
async fn benign_traffic_is_not_detected(_app: Application) -> laravel::Result<()> {
    for path in [
        "/",
        "/login",
        "/dashboard",
        "/up",
        "/build/assets/app-abc123.js",
        "/build/assets/app-abc123.css",
        "/build/manifest.json",
    ] {
        assert_eq!(kind_of(path, None, Some(CHROME)), None, "{path}");
    }

    for query in [
        "search=union",
        "search=select",
        "search=select%20all",
        "search=o'brien",
        "search=a+b",
        "search=union+selection",
        "search=rock+'n'+roll",
        r##"color="#fff""##,
        "page=2&sort=name",
    ] {
        assert_eq!(kind_of("/users", Some(query), Some(CHROME)), None, "{query}");
    }

    assert_eq!(
        inspect("/", None, Some(CHROME), Some("https://example.com/login")),
        None
    );

    Ok(())
}

#[laravel::test]
async fn uploads_with_code_or_executables_are_detected(_app: Application) -> laravel::Result<()> {
    assert_eq!(inspect_upload(b"<?php system($_GET['c']); ?>"), Some("php_tag"));
    assert_eq!(inspect_upload(b"name\n<SCRIPT>alert(1)</SCRIPT>\n"), Some("script_tag"));
    assert_eq!(inspect_upload(b"#!/bin/sh\nrm -rf /\n"), Some("shebang"));
    assert_eq!(inspect_upload(b"MZ\x90\x00\x03"), Some("windows_executable"));
    assert_eq!(inspect_upload(b"\x7fELF\x02\x01"), Some("elf_binary"));

    assert_eq!(inspect_upload(b"name,email\nAda,ada@example.com\n"), None);
    assert_eq!(inspect_upload(b"name,role\nAda,system administrator\n"), None);
    assert_eq!(inspect_upload(b""), None);

    let mut late = vec![b'a'; 8 * 1024];
    late.extend_from_slice(b"<?php");
    assert_eq!(inspect_upload(&late), None);

    Ok(())
}

#[laravel::test]
async fn probe_prefixes_only_match_at_a_boundary(_app: Application) -> laravel::Result<()> {
    for path in ["/.env", "/.env.local", "/.git/config", "/wp-admin/x", "/pma", "/pma/"] {
        assert_eq!(
            kind_of(path, None, None),
            Some((Kind::AttackProbe, Location::Path)),
            "{path}"
        );
    }

    for path in [
        "/pmaterials",
        "/.github-pages",
        "/.github",
        "/adminer-guide",
        "/actuators",
    ] {
        assert_eq!(kind_of(path, None, None), None, "{path}");
    }

    Ok(())
}

#[laravel::test]
async fn upload_markers_ignore_lookalike_text(_app: Application) -> laravel::Result<()> {
    assert_eq!(inspect_upload(b"MZ Corp,mz@example.com\n"), None);
    assert_eq!(inspect_upload(b"MZ\0\0"), Some("windows_executable"));

    for benign in ["filesystem(x)", "medieval(x)", "my_shell_exec(x)"] {
        assert_eq!(inspect_upload(benign.as_bytes()), None, "{benign}");
    }

    for (payload, name) in [
        ("system($x)", "system_call"),
        ("@eval ($x)", "eval_call"),
        ("x;passthru($x)", "passthru_call"),
        ("=shell_exec($x)", "shell_exec_call"),
        ("BASE64_DECODE($x)", "base64_decode_call"),
    ] {
        assert_eq!(inspect_upload(payload.as_bytes()), Some(name), "{payload}");
    }

    Ok(())
}

#[laravel::test]
async fn upload_function_markers_require_call_syntax(_app: Application) -> laravel::Result<()> {
    assert_eq!(inspect_upload(b"Login system (admin)"), None);
    assert_eq!(inspect_upload(b"filesystem(x)"), None);

    assert_eq!(inspect_upload(b"system('id')"), Some("system_call"));
    assert_eq!(inspect_upload(b"eval($_POST['x'])"), Some("eval_call"));
    assert_eq!(inspect_upload(br#"base64_decode("aGk=")"#), Some("base64_decode_call"));

    Ok(())
}
