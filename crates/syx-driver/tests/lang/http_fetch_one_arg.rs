//! `Http.fetch(url:)` / `Http.post(url:body:)` must match host arity.
//! `fetch` is 1-arg GET; a 2-pop `HttpRequest` CallHost is MIR081.

use std::io::Write;

fn run_src(src: &str) -> (i32, Vec<String>) {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    let path = f.into_temp_path().keep().expect("keep");
    let out = syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default());
    let _ = std::fs::remove_file(&path);
    out.unwrap_or_else(|e| {
        panic!(
            "expected Ok, got {}:{}",
            e.code.as_deref().unwrap_or("?"),
            e.message
        )
    })
}

#[test]
fn http_fetch_and_post_pass_call_host_floor() {
    let (code, printed) = run_src(
        r#"
import Networking
func main() {
    do {
        let resp = Http.fetch(url: "http://127.0.0.1:1/syx-fetch")
        print("fetch")
        print(resp.status)
    } catch (e) {
        print("fetch-caught")
    }
    do {
        let posted = Http.post(url: "http://127.0.0.1:1/syx-post", body: "hi")
        print("post")
        print(posted.status)
    } catch (e) {
        print("post-caught")
    }
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert!(
        lines.iter().any(|l| l.contains("fetch")),
        "fetch CallHost did not run: {printed:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("post")),
        "post CallHost did not run: {printed:?}"
    );
}
