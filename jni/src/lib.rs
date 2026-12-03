//! JNI-обёртка ядра для Android: класс xyz.mikaelavpn.app.Core. Все данные — JSON-строки.
use jni::objects::{JClass, JString};
use jni::sys::{jint, jstring};
use jni::JNIEnv;
use mikaela_core::route::{norm_domain, Platform, Rule};
use mikaela_core::session::{build, Opts};
use mikaela_core::sub::{build_entries, parse, Host};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;

fn get(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(|x| x.into()).unwrap_or_default()
}
fn put(env: &mut JNIEnv, s: String) -> jstring {
    env.new_string(s).map(|x| x.into_raw()).unwrap_or(std::ptr::null_mut())
}
fn guard(f: impl FnOnce() -> String) -> String {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| json!({"error": "ошибка ядра"}).to_string())
}

/// Подписка (текст ответа панели) → {"list":[серверы], "ph": заглушек} или {"error": "..."}.
#[no_mangle]
pub extern "system" fn Java_xyz_mikaelavpn_app_Core_servers(mut env: JNIEnv, _c: JClass, sub: JString) -> jstring {
    let sub = get(&mut env, &sub);
    let out = guard(|| match parse(&sub) {
        Ok(arr) => { let (l, ph) = build_entries(&arr); json!({"list": l, "ph": ph}).to_string() }
        Err(e) => json!({"error": e}).to_string(),
    });
    put(&mut env, out)
}

/// Сессия VPN: {"xray":[{"port","cfg"}], "sb": конфиг sing-box, "missing": [...]}.
/// opts: {"xray_port", "pre_port"}; rules: [{"kind","value","action","servers"}].
#[no_mangle]
pub extern "system" fn Java_xyz_mikaelavpn_app_Core_session(mut env: JNIEnv, _c: JClass, sub: JString, tag: JString, rules: JString, opts: JString) -> jstring {
    let (sub, tag, rules, opts) = (get(&mut env, &sub), get(&mut env, &tag), get(&mut env, &rules), get(&mut env, &opts));
    let out = guard(|| {
        let arr = match parse(&sub) { Ok(a) => a, Err(e) => return json!({"error": e}).to_string() };
        let all = build_entries(&arr).0;
        let Some(e) = all.iter().find(|x| x.tag == tag).or(all.first()) else { return json!({"error": "нет серверов"}).to_string() };
        let rs: Vec<Rule> = serde_json::from_str(&rules).unwrap_or_default();
        let o: Value = serde_json::from_str(&opts).unwrap_or(json!({}));
        let port = |k: &str, d: u16| o.get(k).and_then(Value::as_u64).map(|v| v as u16).unwrap_or(d);
        let s = build(e, &all, &rs, &HashMap::new(), &Opts {
            platform: Platform::Android, mode: "tun".into(), level: "warning".into(),
            xray_port: port("xray_port", 10808), pre_port: port("pre_port", 10810), proxy_port: 0, exclude: vec![],
        });
        json!({
            "xray": s.xray.iter().map(|x| json!({"port": x.port, "cfg": x.cfg, "server": x.server})).collect::<Vec<_>>(),
            "sb": s.singbox, "missing": s.missing, "tag": e.tag
        }).to_string()
    });
    put(&mut env, out)
}

/// Домен для правила: «example.com», «.ru» или "" если неверный.
#[no_mangle]
pub extern "system" fn Java_xyz_mikaelavpn_app_Core_normDomain(mut env: JNIEnv, _c: JClass, s: JString) -> jstring {
    let s = get(&mut env, &s);
    let out = guard(|| norm_domain(&s));
    put(&mut env, out)
}

/// Пинг: лучшее время TCP-соединения среди узлов [{"host","port"}], мс; -1 — не отвечает.
#[no_mangle]
pub extern "system" fn Java_xyz_mikaelavpn_app_Core_ping(mut env: JNIEnv, _c: JClass, hosts: JString, timeout_ms: jint) -> jint {
    let hosts = get(&mut env, &hosts);
    catch_unwind(AssertUnwindSafe(|| {
        let hs: Vec<Host> = serde_json::from_str(&hosts).unwrap_or_default();
        let t = Duration::from_millis(timeout_ms.max(100) as u64);
        let rs: Vec<i32> = std::thread::scope(|s| {
            let j: Vec<_> = hs.iter().map(|h| s.spawn(move || mikaela_core::ping::tcp(h, None, t).ms)).collect();
            j.into_iter().map(|x| x.join().unwrap_or(-1)).collect()
        });
        rs.into_iter().filter(|m| *m >= 0).min().unwrap_or(-1)
    })).unwrap_or(-1)
}
