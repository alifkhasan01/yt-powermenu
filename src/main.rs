use gtk4::glib::clone;
use gtk4::prelude::*;
use gtk4::{
    glib, AlertDialog, Application, ApplicationWindow, Box as GtkBox, Button, CssProvider,
    EventControllerKey, Label, Orientation, STYLE_PROVIDER_PRIORITY_APPLICATION,
};
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

const APP_ID: &str = "com.ytpower.menu";

fn run_action(cmd: &str, args: &[&str]) {
    let cmd = cmd.to_string();
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    std::thread::spawn(move || {
        let _ = Command::new(&cmd).args(&args).spawn();
    });
}

fn lock() {
    run_action("bash", &["-c", "pidof hyprlock || hyprlock"]);
}

fn suspend() {
    // run_action("systemctl", &["suspend"]);
    run_action("bash", &["-c", "pidof hyprlock || hyprlock & Sleep 1; systemctl suspend"]);
}

fn reboot() {
    run_action("bash", &[
        "-c",
        "if command -v hyprshutdown &>/dev/null; then hyprshutdown -t 'Restarting...' --post-cmd reboot; else systemctl reboot; fi",
    ]);
}

fn poweroff() {
    run_action("bash", &[
        "-c",
        "if command -v hyprshutdown &>/dev/null; then hyprshutdown -t 'Shutting down...' --post-cmd 'shutdown -P 0'; else systemctl poweroff; fi",
    ]);
}

fn logout() {
    run_action("bash", &[
        "-c",
        "command -v hyprshutdown >/dev/null 2>&1 && hyprshutdown || hyprctl dispatch 'hl.dsp.exit()'",
    ]);
}

struct Action {
    label: &'static str,
    icon: &'static str,
    accent_class: &'static str,
    confirm: bool,
    run: fn(),
}

const ACTIONS: &[Action] = &[
    Action { label: "Lock",     icon: "\u{f023}", accent_class: "accent-blue",   confirm: false, run: lock },
    Action { label: "Sleep",    icon: "\u{f186}", accent_class: "accent-lavender", confirm: false, run: suspend },
    Action { label: "Logout",   icon: "\u{f2f5}", accent_class: "accent-green",  confirm: false, run: logout },
    Action { label: "Reboot",   icon: "\u{f021}", accent_class: "accent-peach",  confirm: true,  run: reboot },
    Action { label: "Shutdown", icon: "\u{f011}", accent_class: "accent-red",    confirm: true,  run: poweroff },
];

fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    load_css();

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Power Menu")
        .resizable(false)
        .decorated(false)
        .default_width(480)
        .default_height(220)
        .build();
    window.add_css_class("power-menu-window");

    let root = GtkBox::new(Orientation::Vertical, 0);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(28);
    root.set_margin_end(28);

    let title = Label::new(Some("Mau ngapain?"));
    title.add_css_class("power-menu-title");
    title.set_margin_bottom(20);
    root.append(&title);

    let button_row = GtkBox::new(Orientation::Horizontal, 18);
    button_row.set_halign(gtk4::Align::Center);

    let buttons = Rc::new(RefCell::new(Vec::new()));

    for action in ACTIONS {
        let btn_box = GtkBox::new(Orientation::Vertical, 8);

        let icon_label = Label::new(Some(action.icon));
        icon_label.add_css_class("power-icon");

        let button = Button::builder().child(&icon_label).build();
        button.add_css_class("power-button");
        button.add_css_class(action.accent_class);
        buttons.borrow_mut().push(button.clone());

        let caption = Label::new(Some(action.label));
        caption.add_css_class("power-caption");

        btn_box.append(&button);
        btn_box.append(&caption);
        button_row.append(&btn_box);

        let confirm = action.confirm;
        let label = action.label;
        let run = action.run;

        button.connect_clicked(clone!(
            #[weak] window,
            move |_| {
                if confirm {
                    confirm_and_run(&window, label, run);
                } else {
                    run();
                    window.close();
                }
            }
        ));
    }

    root.append(&button_row);
    window.set_child(Some(&root));

    // Set initial focus on first button
    buttons.borrow().first().map(|b| b.grab_focus());

    let key_controller = EventControllerKey::new();
    let window_weak = window.downgrade();
    let buttons_nav = buttons.clone();
    key_controller.connect_key_pressed(move |_, keyval, _, _| {
        match keyval {
            gtk4::gdk::Key::Escape => {
                if let Some(window) = window_weak.upgrade() {
                    window.close();
                }
                glib::Propagation::Stop
            }
            gtk4::gdk::Key::Right | gtk4::gdk::Key::Down => {
                let b = buttons_nav.borrow();
                let current = b.iter().position(|btn| btn.is_focus());
                if let Some(i) = current {
                    let next = (i + 1) % b.len();
                    b[next].grab_focus();
                }
                glib::Propagation::Stop
            }
            gtk4::gdk::Key::Left | gtk4::gdk::Key::Up => {
                let b = buttons_nav.borrow();
                let current = b.iter().position(|btn| btn.is_focus());
                if let Some(i) = current {
                    let prev = (i + b.len() - 1) % b.len();
                    b[prev].grab_focus();
                }
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    });
    window.add_controller(key_controller);

    window.present();
}

fn confirm_and_run(window: &ApplicationWindow, action_label: &str, run: fn()) {
    let dialog = AlertDialog::builder()
        .modal(true)
        .message(format!("{} sekarang?", action_label))
        .detail("Aksi ini gak bisa dibatalin setelah jalan.")
        .buttons(["Batal", action_label])
        .cancel_button(0)
        .default_button(0)
        .build();

    glib::MainContext::default().spawn_local(clone!(
        #[weak] window,
        async move {
            let answer = dialog.choose_future(Some(&window)).await;
            if let Ok(1) = answer {
                run();
                window.close();
            }
        }
    ));
}

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_data(CSS);

    gtk4::style_context_add_provider_for_display(
        &gtk4::gdk::Display::default().expect("Gagal ambil display default"),
        &provider,
        STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

const CSS: &str = r#"
window.power-menu-window {
    background-color: #1e1e2e;
    border-radius: 18px;
}

.power-menu-title {
    color: #cdd6f4;
    font-family: "JetBrainsMono Nerd Font", monospace;
    font-size: 18px;
    font-weight: 600;
}

.power-button {
    min-width: 84px;
    min-height: 84px;
    border-radius: 999px;
    background-color: #313244;
    border: 2px solid #45475a;
    transition: all 150ms ease-in-out;
}

.power-button:hover,
.power-button:focus-visible {
    background-color: #45475a;
}

.power-icon {
    font-family: "JetBrainsMono Nerd Font", monospace;
    font-size: 28px;
    color: #cdd6f4;
}

.power-caption {
    font-family: "JetBrainsMono Nerd Font", monospace;
    font-size: 12px;
    color: #a6adc8;
}

.accent-blue:hover,
.accent-blue:focus-visible { border-color: #89b4fa; }
.accent-blue .power-icon   { color: #89b4fa; }

.accent-lavender:hover,
.accent-lavender:focus-visible { border-color: #b4befe; }
.accent-lavender .power-icon   { color: #b4befe; }

.accent-peach:hover,
.accent-peach:focus-visible { border-color: #fab387; }
.accent-peach .power-icon   { color: #fab387; }

.accent-red:hover,
.accent-red:focus-visible { border-color: #f38ba8; }
.accent-red .power-icon   { color: #f38ba8; }

.accent-green:hover,
.accent-green:focus-visible { border-color: #a6e3a1; }
.accent-green .power-icon   { color: #a6e3a1; }
"#;
