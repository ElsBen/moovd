use dioxus::prelude::*;
static CSS: Asset = asset!("./cards.css");

// To Do Inhalte dynamisch einfügen
// Am besten mit dem Link tag arbeiten um die Karten Klickbar zu machen
#[component]
pub fn Cards() -> Element {
    rsx! {
        document::Stylesheet { href: CSS }
        section {
            class: "card-row",
            div {
                class: "container",
                // Testinhalte
                div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://static0.colliderimages.com/wordpress/wp-content/uploads/sharedimages/2026/10/blade-runner-2099-poster.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Blade Runner 2099"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                },
                div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://cdn.kinocheck.com/i/386jrqjzcn.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Das fünfte Element"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
    
                },
                    div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://images.justwatch.com/poster/191628649/s718/Per-Anhalter-durch-die-Galaxis.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Per Anhalter durch die Galaxis "
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                },
                div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://image.tmdb.org/t/p/original/njdi6pqr1Tg7HVp7HR2CS3lBO1H.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Die Ritter der Kokosnuss"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                },
                div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://static0.colliderimages.com/wordpress/wp-content/uploads/sharedimages/2026/10/blade-runner-2099-poster.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Blade Runner 2099"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                },
             
            }
        },
        section {
            class: "card-row",
            div {
                class: "container",

                // Testinhalte
                div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://images.justwatch.com/poster/191628649/s718/Per-Anhalter-durch-die-Galaxis.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Per Anhalter durch die Galaxis"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                },
                div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://image.tmdb.org/t/p/original/njdi6pqr1Tg7HVp7HR2CS3lBO1H.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Die Ritter der Kokosnuss"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                },
                   div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://cdn.kinocheck.com/i/386jrqjzcn.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Das fünfte Element"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
    
                },
                    div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://images.justwatch.com/poster/191628649/s718/Per-Anhalter-durch-die-Galaxis.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Per Anhalter durch die Galaxis"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                },
                div {
                    class: "card",
                    div {
                        class: "image-container",
                        img {
                            class: "card-image",
                            src: "https://image.tmdb.org/t/p/original/njdi6pqr1Tg7HVp7HR2CS3lBO1H.jpg"
                        }
                    },
                    div {
                        class: "text-container",
                        h3 {
                            "Die Ritter der Kokosnuss"
                        },
                        p { "Hier steht ein cooler Kurzbeschreibungstext" }
                    }
                }
            }
        }

    }
}
