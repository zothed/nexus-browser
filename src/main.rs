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

const TOOLBAR_HEIGHT: f64 = 130.0;

fn content_bounds(window: &Window) -> Rect {
    let size = window.inner_size();
    Rect {
        position: LogicalPosition::new(0.0, TOOLBAR_HEIGHT).into(),
        size: LogicalSize::new(
            (size.width as f64).max(1.0),
            (size.height as f64 - TOOLBAR_HEIGHT).max(1.0),
        )
        .into(),
    }
}

fn create_tab(window: &Window) -> wry::Result<Tab> {
    // In Wry 0.47 these builder methods return the builder, not Result.
    let webview = WebViewBuilder::new()
        .with_url("about:blank")
        .with_bounds(content_bounds(window))
        .build_as_child(window)?;
    webview.set_visible(false)?;
    Ok(Tab {
        webview,
        loaded: false,
    })
}

fn encode_query(query: &str) -> String {
    let mut encoded = String::new();
    for byte in query.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{:02X}", byte));
        }
    }
    encoded
}

fn prepare_url(input: &str) -> String {
    let value = input.trim();
    if value.is_empty() {
        return "about:blank".to_string();
    }
    if value.starts_with("https://") || value.starts_with("http://") {
        return value.to_string();
    }
    if !value.chars().any(char::is_whitespace) && value.contains('.') {
        return format!("https://{value}");
    }
    format!("https://yandex.ru/search/?text={}", encode_query(value))
}

const HTML: &str = r##"<!doctype html>
<html lang="ru"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
*{box-sizing:border-box}body{margin:0;background:#080d1b;color:#eef3ff;font-family:Arial,sans-serif}
.browser{min-height:100vh;background:radial-gradient(ellipse at 50% 20%,#142d5c 0%,transparent 58%),#080d1b}
.tabs{height:58px;display:flex;align-items:center;padding:10px 18px 0;gap:8px;overflow-x:auto}
.tab{background:rgba(255,255,255,.09);border:1px solid rgba(255,255,255,.12);border-radius:12px 12px 0 0;padding:12px 14px;color:#dce8fa;cursor:pointer;display:flex;align-items:center;gap:12px;min-width:100px;max-width:220px}
.tab.active{background:rgba(83,151,255,.22);border-color:#5599ff}.tab-name{overflow:hidden;white-space:nowrap;text-overflow:ellipsis;flex:1}.close{color:#aabbd2;cursor:pointer}
button{cursor:pointer;color:#e9f1ff;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.12);border-radius:11px;min-width:42px;height:42px;font-size:18px}
button:hover{background:rgba(90,155,255,.25)}.add{width:35px;min-width:35px;height:35px}
.toolbar{height:72px;display:flex;align-items:center;gap:10px;padding:14px 20px;background:rgba(255,255,255,.055);border-top:1px solid rgba(255,255,255,.08);border-bottom:1px solid rgba(255,255,255,.08)}
.address{flex:1;min-width:80px;height:42px;border-radius:13px;border:1px solid rgba(255,255,255,.13);background:rgba(255,255,255,.09);color:white;padding:0 18px;font-size:14px;outline:none}
.address:focus,.search:focus{border-color:#75baff}.home{min-height:calc(100vh - 130px);display:flex;align-items:center;justify-content:center;text-align:center;padding:30px}
.logo{font-size:58px;font-weight:700;letter-spacing:9px;background:linear-gradient(110deg,#fff,#65aaff);color:transparent;background-clip:text}
.subtitle{color:#8797ae;letter-spacing:4px;font-size:11px;margin-top:12px}.search{margin-top:35px;width:min(540px,85vw);height:54px;border-radius:17px;border:1px solid rgba(255,255,255,.15);background:rgba(255,255,255,.08);color:white;padding:0 20px;font-size:15px;outline:none}
.note{margin-top:22px;color:#718198;font-size:12px}
</style></head><body><div class="browser">
<div class="tabs" id="tabs"></div>
<div class="toolbar"><button onclick="send('BACK')" title="Назад">←</button><button onclick="send('FORWARD')" title="Вперёд">→</button><button onclick="send('RELOAD')" title="Обновить">↻</button>
<input class="address" id="address" placeholder="Введите адрес или поисковый запрос" onkeydown="if(event.key==='Enter')searchAddress()">
<button onclick="searchAddress()" title="Перейти">➜</button></div>
<div class="home"><div><div class="logo">NEXUS</div><div class="subtitle">YOUR SPACE ON THE INTERNET</div>
<input class="search" id="search" placeholder="Поиск через Яндекс" onkeydown="if(event.key==='Enter')searchHome()"><div class="note">PRIVATE · FAST · SECURE</div></div></div>
</div><script>
let tabs=[{name:'Новая вкладка'}],active=0;
function send(m){if(window.ipc)window.ipc.postMessage(m)}
function renderTabs(){const root=document.getElementById('tabs');root.innerHTML='';tabs.forEach((tab,i)=>{const el=document.createElement('div');el.className='tab'+(i===active?' active':'');const name=document.createElement('span');name.className='tab-name';name.textContent=tab.name;const close=document.createElement('span');close.className='close';close.textContent='×';close.onclick=e=>{e.stopPropagation();closeTab(i)};el.append(name,close);el.onclick=()=>{active=i;renderTabs();send('SELECT:'+i)};root.appendChild(el)});const add=document.createElement('button');add.className='add';add.textContent='+';add.onclick=newTab;root.appendChild(add)}
function newTab(){tabs.push({name:'Новая вкладка'});active=tabs.length-1;renderTabs();send('NEW')}
function closeTab(i){if(tabs.length===1){tabs[0].name='Новая вкладка';active=0;renderTabs();send('CLOSE:0');return}tabs.splice(i,1);if(active>i)active--;else if(active>=tabs.length)active=tabs.length-1;renderTabs();send('CLOSE:'+i);send('SELECT:'+active)}
function navigate(v){v=v.trim();if(!v)return;tabs[active].name=v;renderTabs();document.getElementById('address').value=v;send('NAV:'+v)}
function searchAddress(){navigate(document.getElementById('address').value)}
function searchHome(){const v=document.getElementById('search').value;document.getElementById('address').value=v;navigate(v)}
renderTabs();
</script></body></html>"##;

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("NEXUS Browser")
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .build(&event_loop)
        .expect("Не удалось создать окно NEXUS");

    let ui_proxy: EventLoopProxy<UserEvent> = proxy.clone();
    // with_html() also returns WebViewBuilder in Wry 0.47. The Result is from build().
    let mut ui_webview = WebViewBuilder::new()
        .with_html(HTML)
        .with_ipc_handler(move |request| {
            let message = request.body().trim();
            let event = if message == "NEW" {
                Some(UserEvent::NewTab)
            } else if message == "BACK" {
                Some(UserEvent::Back)
            } else if message == "FORWARD" {
                Some(UserEvent::Forward)
            } else if message == "RELOAD" {
                Some(UserEvent::Reload)
            } else if let Some(value) = message.strip_prefix("NAV:") {
                Some(UserEvent::Navigate(value.to_string()))
            } else if let Some(value) = message.strip_prefix("SELECT:") {
                value.parse::<usize>().ok().map(UserEvent::SelectTab)
            } else if let Some(value) = message.strip_prefix("CLOSE:") {
                value.parse::<usize>().ok().map(UserEvent::CloseTab)
            } else {
                None
            };
            if let Some(event) = event {
                let _ = ui_proxy.send_event(event);
            }
        })
        .build(&window)?;

    let mut tabs = vec![create_tab(&window)?];
    let mut active = 0usize;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::NewTab) => {
                match create_tab(&window) {
                    Ok(tab) => {
                        for old in &tabs { let _ = old.webview.set_visible(false); }
                        tabs.push(tab);
                        active = tabs.len() - 1;
                    }
                    Err(error) => eprintln!("Не удалось создать вкладку: {error}"),
                }
            }
            Event::UserEvent(UserEvent::SelectTab(index)) => {
                if index < tabs.len() {
                    for (i, tab) in tabs.iter().enumerate() {
                        let _ = tab.webview.set_visible(i == index && tab.loaded);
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
                        if active > index { active -= 1; }
                        else if active >= tabs.len() { active = tabs.len() - 1; }
                        for (i, tab) in tabs.iter().enumerate() {
                            let _ = tab.webview.set_visible(i == active && tab.loaded);
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::Navigate(input)) => {
                if let Some(tab) = tabs.get_mut(active) {
                    let url = prepare_url(&input);
                    match tab.webview.load_url(&url) {
                        Ok(()) => {
                            tab.loaded = true;
                            let _ = tab.webview.set_visible(true);
                        }
                        Err(error) => eprintln!("Ошибка навигации: {error}"),
                    }
                }
            }
            Event::UserEvent(UserEvent::Back) => {
                if let Some(tab) = tabs.get(active) {
                    let _ = tab.webview.evaluate_script("history.back();");
                }
            }
            Event::UserEvent(UserEvent::Forward) => {
                if let Some(tab) = tabs.get(active) {
                    let _ = tab.webview.evaluate_script("history.forward();");
                }
            }
            Event::UserEvent(UserEvent::Reload) => {
                if let Some(tab) = tabs.get(active) {
                    let _ = tab.webview.evaluate_script("location.reload();");
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let size = window.inner_size();
                let _ = ui_webview.set_bounds(Rect {
                    position: LogicalPosition::new(0.0, 0.0).into(),
                    size: LogicalSize::new(size.width as f64, size.height as f64).into(),
                });
                let bounds = content_bounds(&window);
                for tab in &tabs { let _ = tab.webview.set_bounds(bounds); }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
