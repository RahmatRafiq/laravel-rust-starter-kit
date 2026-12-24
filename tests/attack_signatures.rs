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
    for (file, name) in [
        (&b"<?php system($_GET['c']); ?>"[..], "php_tag"),
        (b"\xef\xbb\xbf\r\n\n  <?PHP echo 1;", "php_tag"),
        (b"<?= $x ?>", "php_short_echo_tag"),
        (b"<%@ page language=\"java\" %>", "server_page_directive"),
        (b"\n<% eval request(\"c\") %>", "server_page_directive"),
        (b"#!/bin/sh\nrm -rf /\n", "shebang"),
        (b"#! /usr/bin/env python\n", "shebang"),
        (b"MZ\x90\x00\x03", "windows_executable"),
        (b"\x7fELF\x02\x01", "elf_binary"),
    ] {
        assert_eq!(inspect_upload(file), Some(name), "{file:?}");
    }

    Ok(())
}

#[laravel::test]
async fn upload_text_that_only_mentions_code_is_not_detected(_app: Application) -> laravel::Result<()> {
    for file in [
        "",
        "name,email\nAda,ada@example.com\n",
        "MZ Corp,mz@example.com\n",
        "name\n<SCRIPT>alert(1)</SCRIPT>\n",
        "title,body\nBatch,\"system(\"\"pause\"\")\"\n",
        "title,body\nJs,\"eval(\"\"x\"\")\"\n",
        "title,body\nPhp,<?php echo 1; ?>\n",
        "title,body\nAsp,<%@ page %>\n",
        "title,body\nShell,#!/bin/sh\n",
    ] {
        assert_eq!(inspect_upload(file.as_bytes()), None, "{file}");
    }

    let mut late = vec![b' '; 8 * 1024];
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
async fn probes_are_found_below_the_root(_app: Application) -> laravel::Result<()> {
    for path in ["/api/.env", "/laravel/.env.production", "/app/.git/config"] {
        assert_eq!(
            kind_of(path, None, None),
            Some((Kind::AttackProbe, Location::Path)),
            "{path}"
        );
    }

    for path in [
        "/settings/environment",
        "/posts/git-tips",
        "/docs/.github",
        "/a/.environment",
    ] {
        assert_eq!(kind_of(path, None, None), None, "{path}");
    }

    Ok(())
}

#[laravel::test]
async fn sleep_and_benchmark_need_a_numeric_argument(_app: Application) -> laravel::Result<()> {
    for query in [
        "id=1;sleep(5)",
        "id=1 AND SLEEP(5)",
        "id=pg_sleep(5)",
        "id=benchmark(1000000,md5(1))",
    ] {
        assert_eq!(
            kind_of("/posts", Some(query), None),
            Some((Kind::AttackSqli, Location::Query)),
            "{query}"
        );
    }

    for query in [
        "search=deep sleep (live)",
        "search=asleep (remix)",
        "search=asleep(2)",
        "search=benchmark (notes)",
    ] {
        assert_eq!(kind_of("/posts", Some(query), None), None, "{query}");
    }

    Ok(())
}
