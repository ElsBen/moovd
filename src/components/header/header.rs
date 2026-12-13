use dioxus::prelude::*;
static CSS: Asset = asset!("./header.css");
static ICON: Asset = asset!("assets/image.png");

#[component]
pub fn Header() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        header {
            class: "header-container",
            div {
                class: "container",
                div { class: "left-header",
                    p {
                        "Anderer Inhalt"
                    }
                },
                div {
                    class: "right-header",
                    p {
                        "Moovd 🐄"
                    },
                    img { src: ICON }
                }
            }
        }
    }
}
