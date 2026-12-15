use dioxus::prelude::*;
static CSS: Asset = asset!("./header.css");
// static ICON: Asset = asset!("assets/image.png");

#[component]
pub fn Header() -> Element {
    let mut isOpen = use_signal(|| false);
    rsx! {
        document::Stylesheet { href: CSS }
        header {
            class: "header-container",
            div {
                class: "container",
                div { class: "left-header",
                button {
                    class: "menu-button",
                    onclick: move |_| isOpen.set(!isOpen()),
                    "Menü"
                },
                if isOpen() {
                    ul {
                        class: "menu",
                        li {
                            a {
                                href: "/",
                                "Übersicht"
                            }
                        },
                        li {
                            a {
                                href: "/",
                                "Detailansicht"
                            }
                        },
                        li {
                            a {
                                href: "/",
                                "Neuer Eintrag"
                            }
                        }
                    }
                }
                },
                div {
                    class: "right-header",
                    p {
                        "Moovd 🐄"
                    },
                    // img { src: ICON } TO DO Hier Logo einfügen
                }
            }
        }
    }
}
