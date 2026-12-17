
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();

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
* { box-sizing: border-box; }
body {
    margin: 0;
    background: #0b0e14;
    color: #eef3ff;
    font-family: Arial, sans-serif;
}
.browser {
    min-height: 100vh;
    background:
      radial-gradient(ellipse at 20% 0%, #26364d 0%, transparent 45%),
      #0b0e14;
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
.add {
    background: transparent;
    border: 0;
    color: white;
    font-size: 24px;
}
.toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 20px;
    background: rgba(255,255,255,.055);
    border-top: 1px solid rgba(255,255,255,.08);
    border-bottom: 1px solid rgba(255,255,255,.08);
    backdrop-filter: blur(20px);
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
.address:focus {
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
    font-size: 54px;
    font-weight: 700;
    letter-spacing: 8px;
    background: linear-gradient(110deg,#fff,#8cbcff);
    color: transparent;
    background-clip: text;
}
.subtitle {
    color: #8797ae;
    letter-spacing: 3px;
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
    <div class="tabs" id="tabs">
        <div class="tab">NEXUS · Новая вкладка</div>
        <button class="add" onclick="addTab()">+</button>
    </div>

    <div class="toolbar">
        <button onclick="history.back()">‹</button>
        <button onclick="history.forward()">›</button>
        <button onclick="location.reload()">↻</button>
        <input class="address" id="address"
            placeholder="Введите адрес или поисковый запрос">
        <button onclick="search()">→</button>
    </div>

    <div class="content">
        <div>
            <div class="logo">NEXUS</div>
            <div class="subtitle">YOUR SPACE ON THE INTERNET</div>
            <input class="search" id="search"
                placeholder="Поиск или адрес сайта"
                onkeydown="if(event.key==='Enter') search()">
            <div class="note">PRIVATE · FAST · SECURE</div>
        </div>
    </div>
</div>

<script>
function addTab() {
    const tab = document.createElement('div');
    tab.className = 'tab';
    tab.textContent = 'Новая вкладка';
    document.getElementById('tabs').insertBefore(
        tab, document.querySelector('.add')
    );
}
function search() {
    const value =
        document.getElementById('search').value ||
        document.getElementById('address').value;

    if (!value.trim()) return;

    document.querySelector('.note').textContent =
        'Адресная строка будет подключена на следующем этапе';
}
</script>
</body>
</html>
"##;

    let _webview = WebViewBuilder::new()
        .with_html(html)
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

