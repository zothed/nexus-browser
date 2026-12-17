
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};

use wry::WebViewBuilder;

#[derive(Debug)]
enum UserEvent {
    Navigate(String),
}

fn encode_query(query: &str) -> String {
    let mut encoded = String::new();

    for byte in query.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'~')
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{:02X}", byte));
        }
    }

    encoded
}

fn prepare_url(input: &str) -> String {
    let value = input.trim();

    if value.starts_with("https://") || value.starts_with("http://") {
        return value.to_string();
    }

    if !value.contains(char::is_whitespace) && value.contains('.') {
        return format!("https://{}", value);
    }

    format!(
        "https://yandex.ru/search/?text={}",
        encode_query(value)
    )
}

fn main() -> wry::Result<()> {
    let event_loop =
        EventLoopBuilder::<UserEvent>::with_user_event().build();

    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("NEXUS Browser")
        .with_inner_size(tao::dpi::LogicalSize::new(1200.0, 800.0))
        .build(&event_loop)
        .unwrap();

    let html = r##"
<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">

<style>
* {
    box-sizing: border-box;
}

body {
    margin: 0;
    background: #080d1b;
    color: #eef3ff;
    font-family: Arial, sans-serif;
}

.browser {
    min-height: 100vh;
    background:
        radial-gradient(ellipse at 50% 30%, #142d5c 0%, transparent 55%),
        #080d1b;
}

.tabs {
    height: 58px;
    display: flex;
    align-items: center;
    padding: 10px 18px 0;
    gap: 10px;
}

.tab {
    background: rgba(255,255,255,.09);
    border: 1px solid rgba(255,255,255,.12);
    border-radius: 12px 12px 0 0;
    padding: 13px 22px;
    color: #dce8fa;
}

.toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 20px;
    background: rgba(255,255,255,.055);
    border-top: 1px solid rgba(255,255,255,.08);
    border-bottom: 1px solid rgba(255,255,255,.08);
}

button {
    cursor: pointer;
    color: #e9f1ff;
    background: rgba(255,255,255,.08);
    border: 1px solid rgba(255,255,255,.12);
    border-radius: 11px;
    min-width: 42px;
    height: 42px;
    font-size: 18px;
}

.address {
    flex: 1;
    height: 42px;
    border-radius: 13px;
    border: 1px solid rgba(255,255,255,.13);
    background: rgba(255,255,255,.09);
    color: white;
    padding: 0 18px;
    font-size: 14px;
    outline: none;
}

.address:focus,
.search:focus {
    border-color: #75baff;
}

.content {
    min-height: calc(100vh - 130px);
    display: flex;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 30px;
}

.logo {
    font-size: 58px;
    font-weight: 700;
    letter-spacing: 9px;
    background: linear-gradient(110deg,#fff,#65aaff);
    color: transparent;
    background-clip: text;
}

.subtitle {
    color: #8797ae;
    letter-spacing: 4px;
    font-size: 11px;
    margin-top: 12px;
}

.search {
    margin-top: 35px;
    width: min(540px, 85vw);
    height: 54px;
    border-radius: 17px;
    border: 1px solid rgba(255,255,255,.15);
    background: rgba(255,255,255,.08);
    color: white;
    padding: 0 20px;
    font-size: 15px;
    outline: none;
}

.note {
    margin-top: 22px;
    color: #718198;
    font-size: 12px;
}
</style>
</head>

<body>
<div class="browser">

    <div class="tabs">
        <div class="tab">NEXUS · Новая вкладка</div>
    </div>

    <div class="toolbar">
        <input
            class="address"
            id="address"
            placeholder="Введите адрес или поисковый запрос"
            onkeydown="if(event.key==='Enter') search()"
        >

        <button onclick="search()">→</button>
    </div>

    <div class="content">
        <div>
            <div class="logo">NEXUS</div>

            <div class="subtitle">
                YOUR SPACE ON THE INTERNET
            </div>

            <input
                class="search"
                id="search"
                placeholder="Поиск через Яндекс"
                onkeydown="if(event.key==='Enter') search()"
            >

            <div class="note">
                PRIVATE · FAST · SECURE
            </div>
        </div>
    </div>

</div>

<script>
function search() {
    const value =
        document.getElementById('search').value ||
        document.getElementById('address').value;

    if (!value.trim()) return;

    window.ipc.postMessage(value.trim());
}
</script>

</body>
</html>
"##;

    let webview = WebViewBuilder::new()
        .with_html(html)
        .with_ipc_handler(move |request| {
            let message = request.body().trim().to_string();

            if !message.is_empty() {
                let _ = proxy.send_event(
                    UserEvent::Navigate(message)
                );
            }
        })
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(UserEvent::Navigate(input)) => {
                let url = prepare_url(&input);

                let _ = webview.load_url(&url);
            }

            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }

            _ => {}
        }
    });
}

