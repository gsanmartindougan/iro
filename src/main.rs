use iced::Theme;
use iced::Size;
use iro::App;

fn main() -> iced::Result {
    let embedded = std::env::args().any(|arg| arg == "--forja-embed");
    let mut window = iced::window::Settings::default();
    window.visible = !embedded;
    window.decorations = !embedded;
    window.platform_specific.override_redirect = embedded;

    iced::application(App::new, App::update, App::view)
        .title("IRO")
        .window(window)
        .window_size(Size::new(430.0, 610.0))
        .resizable(false)
        .centered()
        .theme(|_: &App| Theme::Light)
        .run()
}
