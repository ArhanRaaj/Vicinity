use fluent_bundle::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

pub struct I18n {
    bundle: FluentBundle<FluentResource>,
}

impl I18n {
    pub fn english() -> Self {
        let language: LanguageIdentifier = "en-US".parse().expect("en-US is a valid locale");
        let mut bundle = FluentBundle::new(vec![language]);
        let resource = FluentResource::try_new(include_str!("../locales/en-US.ftl").to_owned())
            .expect("Vicinity English locale must be valid Fluent syntax");
        bundle
            .add_resource(resource)
            .expect("Vicinity English locale must not contain duplicate messages");
        Self { bundle }
    }

    pub fn text(&self, key: &str) -> String {
        let message = self
            .bundle
            .get_message(key)
            .unwrap_or_else(|| panic!("missing Vicinity translation: {key}"));
        let pattern = message
            .value()
            .unwrap_or_else(|| panic!("empty Vicinity translation: {key}"));
        let mut errors = Vec::new();
        self.bundle
            .format_pattern(pattern, None, &mut errors)
            .into_owned()
    }
}
