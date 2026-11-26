use leptos::mount::mount_to_body;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::path;
use percent_encoding::percent_decode_str;
use qrcode::QrCode;
use qrcode::render::svg;

fn main() {
    // Shows panics in the browser console instead of failing silently
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

/// "" on a custom domain, own server or locally;
/// "/repo-name" on username.github.io/repo-name.
/// Read from the <base> tag that Trunk fills in at build time.
fn base_path() -> String {
    let origin = window().location().origin().unwrap_or_default();
    let base = document().base_uri().ok().flatten().unwrap_or_default();
    base.strip_prefix(&origin)
        .unwrap_or("/")
        .trim_end_matches('/')
        .to_string()
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router base=base_path()>
            <Routes fallback=|| view! { <main class="page"><p class="title">"404 - not found"</p></main> }>
                <Route path=path!("") view=Message/>
                <Route path=path!("info") view=InfoPage/>
            </Routes>
        </Router>
    }
}

#[component]
fn Message() -> impl IntoView {
    let location = use_location();

    let query = Memo::new(move |_| {
        let raw = location.search.get();
        let decoded = percent_decode_str(raw.trim_start_matches('?'))
            .decode_utf8_lossy()
            .into_owned();

        if decoded.trim().is_empty() {
            "screen".to_string()
        } else {
            decoded
        }
    });

    let title = move || format!("Want to fix the {}?", query.get());

    view! {
        <main class="page glitch-page">
            <p class="title glitch" data-text=title>{title}</p>
            <p class="title glitch" data-text="Join the CIE++!">"Join the CIE++!"</p>
            <p class="subtitle gap">"Now recruiting programmers, vibe coders,"</p>
            <p class="subtitle">"and people interested in the technology that runs Intermate"</p>
            <p class="small gap">"More info:"</p>
            <QrLink path="info"/>
        </main>
    }
}

#[component]
fn InfoPage() -> impl IntoView {
    view! {
        <main class="page">
            <p class="title">"Join the CIE++"</p>
            <p class="subtitle gap">"The CIE++ is the board supporting organ that maintains crucial Intermate infrastructure."</p>
            <p class="subtitle gap">"Projects such as the screens, the server, RGB lightning in the Foosball table, the card linking system for Twelve, Privacy compliance, and more."</p>
            <p class="subtitle gap">"Although we are awesome, we are in need of more people. So Join the CIE++"</p>
            <p class="subtitle gap">"Can't code? No worries, half our systems are UI based anyways."</p>
            <p class="subtitle">"You just need to be enthusiastic about technology."</p>
            <p class="subtitle gap">"For more info, talk to the board or a CIE++ member."</p>
        </main>
    }
}

#[component]
fn QrLink(#[prop(into)] path: String) -> impl IntoView {
    let origin = window().location().origin().unwrap_or_default();
    let url = format!("{origin}{}/{}", base_path(), path.trim_start_matches('/'));

    let svg_code = QrCode::new(url.as_bytes())
        .map(|code| {
            code.render::<svg::Color>()
                .min_dimensions(200, 200)
                .dark_color(svg::Color("#33ff66")) // terminal green
                .light_color(svg::Color("#0b0f0c")) // page background
                .build()
        })
        .unwrap_or_default();

    view! { <div class="qr" inner_html=svg_code></div> }
}
