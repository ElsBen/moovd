use dioxus::prelude::*;
static ICON: Asset = asset!("assets/image.png");

#[component]
pub fn Header() -> Element {
    rsx! {
        header {
            class: "header-container",
            div { class: "left-header",
                p {
                    "Anderer Inhalt"
                }
            },
            div {
                class: "right-header",
                p {
                    "Moovd"
                },
                img { src: ICON }
            }
        }
    }
}
