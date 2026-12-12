use dioxus::prelude::*;

#[component]
pub fn Footer() -> Element {
    rsx! {
        footer { 
            div {
                class: "left-footer"
            },
            div {
                class: "right-footer"
            }
        }
    }
}