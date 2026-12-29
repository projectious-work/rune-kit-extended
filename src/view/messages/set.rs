//! Makes a set of texts from a table, for the areas that have a set of their own.

/// The description of each text, its field and its English default stand together, so that none can
/// be forgotten.
macro_rules! message_set {
    ($(#[$about:meta])+ $name:ident { $($(#[$doc:meta])+ $field:ident: $text:literal,)+ }) => {
        $(#[$about])+
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for $name {
            fn default() -> $name {
                $name {
                    $($field: $text.into(),)+
                }
            }
        }

        impl rune_kit::KitExt for $name {
            fn derive(_: &rune_kit::Kit) -> $name {
                $name::default()
            }
        }
    };
}

pub(super) use message_set;
