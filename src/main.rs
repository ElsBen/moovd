mod components;
use components::cards::cards::Cards;
use components::footer::footer::Footer;
use components::header::header::Header;

use dioxus::prelude::*;

static BG_IMAGE: Asset = asset!("assets/kuhflecken.jpg");
static CSS: Asset = asset!("assets/main.css");

// #[component]
fn main() {
    dioxus::launch(App);
}

#[component]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        document::Style {
            "body {{ background-image: url('{BG_IMAGE}'); background-size: cover; background-attachment: fixed; }}"
        }
        Header {}

        main {
            Cards {}
        }

        Footer {}
    }
}
