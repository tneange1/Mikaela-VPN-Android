package xyz.mikaelavpn.app

/** Rust-ядро (libmikaela.so): подписка, конфиги Xray/sing-box, маршрутизация, пинг. Общее с Windows и Linux. */
object Core {
    init { System.loadLibrary("mikaela") }

    /** Ответ панели → {"list":[серверы], "ph": заглушек} или {"error": "..."}. */
    @JvmStatic external fun servers(sub: String): String

    /** Сессия VPN → {"xray":[{"port","cfg"}], "sb": конфиг sing-box, "missing": [...]} или {"error": "..."}. */
    @JvmStatic external fun session(sub: String, tag: String, rules: String, opts: String): String

    /** «example.com», «.ru» или пустая строка, если значение неверное. */
    @JvmStatic external fun normDomain(s: String): String

    /** Лучшее время TCP-соединения среди узлов [{"host","port"}], мс; -1 — не отвечает. */
    @JvmStatic external fun ping(hosts: String, timeoutMs: Int): Int
}
