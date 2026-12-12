mod components;
use components::cards::cards::Cards;
use components::footer::footer::Footer;
use components::header::header::Header;

use dioxus::prelude::*;
static CSS: Asset = asset!("assets/main.css");

// #[component]
fn main() {
    dioxus::launch(App);
}

#[component]
pub fn App() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        Header {}

        main {
            Cards {}
        }

        Footer {}
    }
}
