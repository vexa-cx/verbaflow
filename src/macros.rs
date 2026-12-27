/// Builds a [`Template`](crate::Template). Fields you leave out come from
/// [`Template::BLANK`](crate::Template::BLANK). Usable in `const` items.
///
/// ```
/// use translation_templates::{template, user, Template};
///
/// const MINE: Template = template! {
///     provider: "Mine",
///     messages: &[user("Translate into [TARGET_LANGUAGE]:\n\n[INPUT_TEXT]")],
/// };
/// assert!(MINE.raw_prompt.is_none());
/// ```
#[macro_export]
macro_rules! template {
    ($($field:ident : $value:expr),* $(,)?) => {{
        #[allow(clippy::needless_update)] // a fully filled template needs no defaults
        let built = $crate::Template {
            $($field: $value,)*
            ..$crate::Template::BLANK
        };
        built
    }};
}

/// Declares the `Provider` enum and ties each variant to its template.
macro_rules! providers {
    ($($name:ident => $template:expr),+ $(,)?) => {
        /// One variant per supported model.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Provider {
            $(#[doc = stringify!($name)] $name,)+
        }

        impl Provider {
            /// Every provider, in declaration order.
            pub const ALL: &'static [Provider] = &[$(Provider::$name),+];

            /// The provider's name, identical to the variant.
            pub const fn name(self) -> &'static str {
                match self { $(Provider::$name => stringify!($name)),+ }
            }

            /// The template of this model.
            pub const fn template(self) -> &'static Template {
                match self {
                    $(Provider::$name => {
                        const TEMPLATE: &Template = &$template;
                        TEMPLATE
                    })+
                }
            }
        }
    };
}

#[macro_export]
macro_rules! format_hash {
    ($len:expr; $value:expr) => {{
        let input = ($value).to_string();
        let hash = blake3::hash(input.as_bytes()).to_hex();
        hash[..($len as usize).min(hash.len())].to_string()
    }};

    ($len:expr; $fmt:expr, $($arg:tt)+) => {
        format_hash!($len; format!($fmt, $($arg)+))
    };

    ($($arg:tt)+) => {
        format_hash!(32; $($arg)+)
    };
}