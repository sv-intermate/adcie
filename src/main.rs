use leptos::html;
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::path;
use percent_encoding::percent_decode_str;
use qrcode::render::svg;
use qrcode::QrCode;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

fn main() {
    // Shows panics in the browser console instead of failing silently
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

/// "" on a custom domain, own server or locally;
/// "/repo-name" on username.github.io/repo-name.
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
            <p class="subtitle gap">"Projects such as the screens, the server, RGB lighting in the Foosball table, the card linking system for Twelve, Privacy compliance, and more."</p>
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

    // Modules use currentColor and the quiet zone is transparent, so the
    // bounce code can recolor the QR just by changing the CSS `color`.
    let svg_code = QrCode::new(url.as_bytes())
        .map(|code| {
            code.render::<svg::Color>()
                .min_dimensions(200, 200)
                .dark_color(svg::Color("currentColor"))
                .light_color(svg::Color("transparent"))
                .build()
        })
        .unwrap_or_default();

    let node = NodeRef::<html::Div>::new();

    // Stop the animation loop when this component is removed
    let stop = Arc::new(AtomicBool::new(false));
    {
        let stop = stop.clone();
        on_cleanup(move || stop.store(true, Ordering::Relaxed));
    }

    Effect::new(move |_| {
        if let Some(el) = node.get() {
            start_bounce(el.into(), stop.clone());
        }
    });

    view! { <div class="qr" node_ref=node inner_html=svg_code></div> }
}

// ---------- DVD-style bouncing ----------

const PALETTE: [&str; 6] = ["#33ff66", "#00e5ff", "#ff0055", "#ffb000", "#b266ff", "#ffffff"];
const DISCO_MS: f64 = 6000.0;
const SPEED: f64 = 0.10; // fraction of the screen's smaller side per second
const CORNER_TOLERANCE: f64 = 0.04; // how close to a corner counts as a corner

// Text positions, in steps of 0.12em. Every move changes BOTH x and y by one
// full step, so strokes in both directions end up on pixels that were off.
const SHIFTS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

struct Bounce {
    init: bool,
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    last: f64,
    color_idx: usize,
    disco_until: f64,
    was_disco: bool,
    shift_idx: usize,
}

fn start_bounce(el: HtmlElement, stop: Arc<AtomicBool>) {
    let win = window();
    let root: Option<HtmlElement> = document()
        .document_element()
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());

    let state = Rc::new(RefCell::new(Bounce {
        init: false,
        x: 0.0,
        y: 0.0,
        dx: 1.0,
        dy: 1.0,
        last: 0.0,
        color_idx: 0,
        disco_until: 0.0,
        was_disco: false,
        shift_idx: 0,
    }));

    let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move |ts: f64| {
        if stop.load(Ordering::Relaxed) {
            // Dropping the closure ends the loop
            f.borrow_mut().take();
            return;
        }

        let win = window();
        let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        let w = el.offset_width() as f64;
        let h = el.offset_height() as f64;

        {
            let mut s = state.borrow_mut();

            if !s.init {
                s.x = vw * 0.3;
                s.y = vh * 0.2;
                s.last = ts;
                s.init = true;
            }

            let dt = ((ts - s.last) / 1000.0).min(0.05);
            s.last = ts;

            let unit = vw.min(vh);
            let speed = unit * SPEED;
            // Different x/y speeds so the path doesn't repeat quickly
            s.x += s.dx * speed * dt;
            s.y += s.dy * speed * 0.78 * dt;

            let (mut hit_x, mut hit_y) = (false, false);
            if s.x <= 0.0 {
                s.x = 0.0;
                s.dx = 1.0;
                hit_x = true;
            } else if s.x + w >= vw {
                s.x = (vw - w).max(0.0);
                s.dx = -1.0;
                hit_x = true;
            }
            if s.y <= 0.0 {
                s.y = 0.0;
                s.dy = 1.0;
                hit_y = true;
            } else if s.y + h >= vh {
                s.y = (vh - h).max(0.0);
                s.dy = -1.0;
                hit_y = true;
            }

            if hit_x || hit_y {
                // Burn-in protection: nudge the text to its next position
                s.shift_idx = (s.shift_idx + 1) % SHIFTS.len();
                if let Some(root) = &root {
                    let (sx, sy) = SHIFTS[s.shift_idx];
                    let st = root.style();
                    let _ = st.set_property("--sx", &sx.to_string());
                    let _ = st.set_property("--sy", &sy.to_string());
                }

                let tol = unit * CORNER_TOLERANCE;
                let near_x = s.x < tol || s.x + w > vw - tol;
                let near_y = s.y < tol || s.y + h > vh - tol;
                let corner = (hit_x && near_y) || (hit_y && near_x);

                if corner {
                    s.disco_until = ts + DISCO_MS;
                } else {
                    s.color_idx = (s.color_idx + 1) % PALETTE.len();
                }
            }

            let st = el.style();
            let _ = st.set_property(
                "transform",
                &format!("translate3d({:.1}px, {:.1}px, 0)", s.x, s.y),
            );

            let disco = ts < s.disco_until;
            if disco {
                let hue = (ts * 0.7) % 360.0;
                let _ = st.set_property("color", &format!("hsl({hue:.0}, 100%, 55%)"));
                if let Some(root) = &root {
                    let bg = format!("hsl({:.0}, 80%, 10%)", (hue + 180.0) % 360.0);
                    let _ = root.style().set_property("background", &bg);
                }
            } else {
                let _ = st.set_property("color", PALETTE[s.color_idx]);
                if s.was_disco {
                    if let Some(root) = &root {
                        let _ = root.style().remove_property("background");
                    }
                }
            }
            s.was_disco = disco;
        }

        let _ = win.request_animation_frame(
            f.borrow().as_ref().unwrap().as_ref().unchecked_ref(),
        );
    }) as Box<dyn FnMut(f64)>));

    let _ = win.request_animation_frame(g.borrow().as_ref().unwrap().as_ref().unchecked_ref());
}