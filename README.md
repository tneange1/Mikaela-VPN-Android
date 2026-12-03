 <div align="center">

# Mikaela VPN для Android

Современный VPN-клиент на базе Xray-core

[**⬇ Скачать APK**](https://github.com/tneange1/Mikaela-VPN-Android/releases/latest/download/Mikaela-VPN.apk)

[Личный кабинет](https://cabinet.mikaelavpn.xyz/) · [Telegram-бот](https://t.me/vpnmikaelabot)

</div>

## Rust-ядро
`core/` — общее ядро Mikaela VPN (то же, что в клиенте для Windows и Linux): разбор подписки, конфиги Xray и sing-box,
маршрутизация по приложениям и доменам, пинг. `jni/` собирает его в `libmikaela.so` (cargo-ndk, arm64), Kotlin вызывает
через `Core.kt`. Интерфейс, уведомления, VpnService и всё системное — на Kotlin.
