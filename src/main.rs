
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};

use wry::{Rect, WebView, WebViewBuilder};

#[derive(Debug)]
enum UserEvent {
    NewTab,
    SelectTab(usize),
    CloseTab(usize),
    Navigate(String),
    Back,
    Forward,
    Reload,
}

struct Tab {
    webview: WebView,
    loaded: bool,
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

fn content_bounds(window: &Window) -> Rect {
    let size = window.inner_size();

    let width = size.width as f64;
    let height = size.height as f64;

    Rect {
        position: LogicalPosition::new(0.0, 130.0).into(),
        size: LogicalSize::new(
            width.max(1.0),
            (height - 130.0).max(1.0),
        )
        .into(),
    }
}

fn create_tab(
    window: &Window,
    proxy: EventLoopProxy<UserEvent>,
) -> wry::Result<Tab> {
    let webview = WebViewBuilder::new()
        .with_url("about:blank")?
        .with_bounds(content_bounds(window))
        .build_as_child(window)?;

    webview.set_visible(false)?;

    let _ = proxy;

    Ok(Tab {
        webview,
        loaded: false,
    })
}

const HTML: &str = r##"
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
    gap: 8px;
    overflow-x: auto;
}

.tab {
    background: rgba(255,255,255,.09);
    border: 1px solid rgba(255,255,255,.12);
    border-radius: 12px 12px 0 0;
    padding: 12px 14px;
    color: #dce8fa;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 100px;
    max-width: 220px;
}

.tab.active {
    background: rgba(83,151,255,.22);
    border-color: #5599ff;
}

.tab-name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    flex: 1;
}

.close {
    color: #aabbd2;
    cursor: pointer;
}

.add {
    width: 35px;
    min-width: 35px;
    height: 35px;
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

button:hover {
    background: rgba(90,155,255,.25);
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

    <div class="tabs" id="tabs"></div>

    <div class="toolbar">
        <button onclick="send('BACK')">←</button>
        <button onclick="send('FORWARD')">→</button>
        <button onclick="send('RELOAD')">↻</button>

        <input
            class="address"
            id="address"
            placeholder="Введите адрес или поисковый запрос"
            onkeydown="if(event.key==='Enter') searchAddress()"
        >

        <button onclick="searchAddress()">➜</button>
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
                onkeydown="if(event.key==='Enter') searchHome()"
            >

            <div class="note">
                PRIVATE · FAST · SECURE
            </div>
        </div>
    </div>

</div>

<script>
let tabs = [{id: 0, name: "Новая вкладка"}];
let active = 0;
let nextId = 1;

function send(message) {
    window.ipc.postMessage(message);
}

function renderTabs() {
    const container = document.getElementById('tabs');
    container.innerHTML = '';

    tabs.forEach((tab, index) => {
        const element = document.createElement('div');
        element.className = 'tab' +
            (index === active ? ' active' : '');

        const name = document.createElement('span');
        name.className = 'tab-name';
        name.textContent = tab.name;

        const close = document.createElement('span');
        close.className = 'close';
        close.textContent = '×';

        close.onclick = (event) => {
            event.stopPropagation();
            closeTab(index);
        };

        element.appendChild(name);
        element.appendChild(close);

        element.onclick = () => {
            active = index;
            renderTabs();
            send('SELECT:' + index);
        };

        container.appendChild(element);
    });

    const add = document.createElement('button');
    add.className = 'add';
    add.textContent = '+';
    add.onclick = newTab;

    container.appendChild(add);
}

function newTab() {
    const id = nextId++;

    tabs.push({
        id: id,
        name: "Новая вкладка"
    });

    active = tabs.length - 1;

    renderTabs();
    send('NEW');
}

function closeTab(index) {
    if (tabs.length === 1) {
        tabs[0].name = "Новая вкладка";
        active = 0;
        renderTabs();
        send('CLOSE:0');
        return;
    }

    tabs.splice(index, 1);

    if (active >= tabs.length) {
        active = tabs.length - 1;
    } else if (index < active) {
        active--;
    } else if (index === active) {
        active = Math.min(index, tabs.length - 1);
    }

    renderTabs();
    send('CLOSE:' + index);
    send('SELECT:' + active);
}

function searchAddress() {
    const value = document.getElementById('address').value;

    if (!value.trim()) return;

    navigate(value);
}

function searchHome() {
    const value = document.getElementById('search').value;

    if (!value.trim()) return;

    document.getElementById('address').value = value;
    navigate(value);
}

function navigate(value) {
    tabs[active].name = value;
    renderTabs();
    send('NAV:' + value);
}

renderTabs();
</script>

</body>
</html>
"##;

fn main() -> wry::Result<()> {
    let event_loop =
        EventLoopBuilder::<UserEvent>::with_user_event().build();

    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("NEXUS Browser")
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .build(&event_loop)
        .unwrap();

    let ui_proxy = proxy.clone();

    let mut ui_webview = WebViewBuilder::new()
        .with_html(HTML)?
        .with_ipc_handler(move |request| {
            let message = request.body().trim();

            if message == "NEW" {
                let _ = ui_proxy.send_event(UserEvent::NewTab);
            } else if message == "BACK" {
                let _ = ui_proxy.send_event(UserEvent::Back);
            } else if message == "FORWARD" {
                let _ = ui_proxy.send_event(UserEvent::Forward);
            } else if message == "RELOAD" {
                let _ = ui_proxy.send_event(UserEvent::Reload);
            } else if let Some(value) = message.strip_prefix("NAV:") {
                let _ = ui_proxy.send_event(
                    UserEvent::Navigate(value.to_string())
                );
            } else if let Some(value) = message.strip_prefix("SELECT:") {
                if let Ok(index) = value.parse::<usize>() {
                    let _ = ui_proxy.send_event(
                        UserEvent::SelectTab(index)
                    );
                }
            } else if let Some(value) = message.strip_prefix("CLOSE:") {
                if let Ok(index) = value.parse::<usize>() {
                    let _ = ui_proxy.send_event(
                        UserEvent::CloseTab(index)
                    );
                }
            }
        })
        .build(&window)?;

    let mut tabs = vec![
        create_tab(&window, proxy.clone())?
    ];

    let mut active: usize = 0;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(UserEvent::NewTab) => {
                match create_tab(&window, proxy.clone()) {
                    Ok(tab) => {
                        for existing in &tabs {
                            let _ = existing.webview.set_visible(false);
                        }

                        tabs.push(tab);
                        active = tabs.len() - 1;
                    }
                    Err(error) => {
                        eprintln!("Не удалось создать вкладку: {}", error);
                    }
                }
            }

            Event::UserEvent(UserEvent::SelectTab(index)) => {
                if index < tabs.len() {
                    for (i, tab) in tabs.iter().enumerate() {
                        let _ = tab.webview.set_visible(
                            i == index && tab.loaded
                        );
                    }

                    active = index;
                }
            }

            Event::UserEvent(UserEvent::CloseTab(index)) => {
                if index < tabs.len() {
                    if tabs.len() == 1 {
                        tabs[0].loaded = false;
                        let _ = tabs[0].webview.set_visible(false);
                        active = 0;
                    } else {
                        tabs.remove(index);

                        if active > index {
                            active -= 1;
                        } else if active >= tabs.len() {
                            active = tabs.len() - 1;
                        }

                        for (i, tab) in tabs.iter().enumerate() {
                            let _ = tab.webview.set_visible(
                                i == active && tab.loaded
                            );
                        }
                    }
                }
            }

            Event::UserEvent(UserEvent::Navigate(input)) => {
                if active < tabs.len() {
                    let url = prepare_url(&input);

                    if let Err(error) = tabs[active].webview.load_url(&url) {
                        eprintln!("Ошибка навигации: {}", error);
                    } else {
                        tabs[active].loaded = true;
                        let _ = tabs[active].webview.set_visible(true);
                    }
                }
            }

            Event::UserEvent(UserEvent::Back) => {
                if active < tabs.len() {
                    let _ = tabs[active].webview.go_back();
                }
            }

            Event::UserEvent(UserEvent::Forward) => {
                if active < tabs.len() {
                    let _ = tabs[active].webview.go_forward();
                }
            }

            Event::UserEvent(UserEvent::Reload) => {
                if active < tabs.len() {
                    let _ = tabs[active].webview.reload();
                }
            }

            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let bounds = content_bounds(&window);

                let _ = ui_webview.set_bounds(Rect {
                    position: LogicalPosition::new(0.0, 0.0).into(),
                    size: LogicalSize::new(
                        window.inner_size().width as f64,
                        window.inner_size().height as f64,
                    ).into(),
                });

                for tab in &tabs {
                    let _ = tab.webview.set_bounds(bounds);
                }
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
