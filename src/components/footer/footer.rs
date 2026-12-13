use dioxus::prelude::*;
static CSS: Asset = asset!("./footer.css");

// Anker-tag durch Link für internes Routing austauschen 
#[component]
pub fn Footer() -> Element {
    rsx! {
        document::Stylesheet  { href: CSS }
        footer {
            div {
                class: "container",
                div {
                    class: "left-footer"
                },
                div {
                    class: "right-footer",
                    ul {
                        class: "footer-menu",
                        li {
                            a {
                                href: "/",
                                "Detailansicht"
                            }
                        },
                        li {
                            a {
                                href: "/",
                                "Übersicht"
                            }
                        }
                    }
                }
            }
        }
    }
}
