use dioxus::prelude::*;
static CSS: Asset = asset!("../assets/main.css");

// #[component]
fn main() {
    dioxus::launch(app);
}

// #[component]
fn app() -> Element {
   rsx! {
    document::Stylesheet { href: CSS }
    section {  
        class: "header-container",
        div { class: "left-header",
            p {
                "Moovd"
            }
        },
        div {  
            class: "right-header",
            p {
                "Anderer Inhalt"
            }
        }
    }
   }
}