//! Texts of the simulation window, in each language of the application.

#[derive(Debug)]
pub struct Texts {
    pub running: &'static str,
    pub elapsed: &'static str,
    pub closes_in: &'static str,
    pub hint: &'static str,
    pub source_link: &'static str,
    pub show: &'static str,
    pub hide: &'static str,
    pub quit: &'static str,
}

const ENGLISH: Texts = Texts {
    running: "Simulation running",
    elapsed: "ELAPSED TIME",
    closes_in: "CLOSES IN",
    hint: "Keep this window open for as long as the Discord quest requires. \
           You can hide it in the notification area.",
    source_link: "Source code on GitHub",
    show: "Show",
    hide: "Hide",
    quit: "Quit",
};

const FRENCH: Texts = Texts {
    running: "Simulation en cours",
    elapsed: "TEMPS ÉCOULÉ",
    closes_in: "FERMETURE DANS",
    hint: "Laissez cette fenêtre ouverte le temps demandé par la quête Discord. \
           Vous pouvez la masquer dans la zone de notification.",
    source_link: "Code source sur GitHub",
    show: "Afficher",
    hide: "Masquer",
    quit: "Quitter",
};

/// Texts for a language code (`en`, `fr`). Any other code falls back to English.
pub fn for_language(code: &str) -> &'static Texts {
    match code {
        "fr" => &FRENCH,
        _ => &ENGLISH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_requested_language() {
        assert_eq!(for_language("fr").quit, "Quitter");
        assert_eq!(for_language("en").quit, "Quit");
    }

    #[test]
    fn falls_back_to_english() {
        assert_eq!(for_language("").quit, "Quit");
        assert_eq!(for_language("de").quit, "Quit");
    }
}
