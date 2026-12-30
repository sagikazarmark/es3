use dioxus::prelude::*;

#[test]
fn app_renders_privacy_first_shell() {
    let html = dioxus_ssr::render_element(rsx! { es3_web::App {} });

    assert!(html.contains("ES3- vagy ET3-fájl megnyitása"));
    assert!(html.contains("lang=\"hu-HU\""));
    assert!(html.contains("A fájlok az Ön eszközén maradnak"));
    assert!(html.contains("a böngészőben dolgozza fel az e-aktát"));
    assert!(html.contains("Válasszon egy e-aktát"));
    assert!(html.contains(".es3 vagy .et3 kiterjesztésű fájl"));
    assert!(html.contains("Nyelv"));
    assert!(html.contains("Magyar"));
    assert!(html.contains("aria-haspopup=\"listbox\""));
}
