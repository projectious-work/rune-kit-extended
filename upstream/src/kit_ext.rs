//! Token groups as typed extensions of the Kit. No gap.

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use rune_kit::{Kit, KitExt};

    #[derive(Clone, Debug, PartialEq)]
    struct Tokens {
        radius: f32,
    }

    impl KitExt for Tokens {
        fn derive(kit: &Kit) -> Self {
            Self {
                radius: kit.radius.md,
            }
        }
    }

    #[test]
    fn a_group_is_derived_until_a_kit_carries_an_override() {
        let base = Kit::neutral(true);

        let derived = base.ext::<Tokens>();
        let themed = base.with_ext(Tokens { radius: 99.0 });

        assert!(matches!(derived, Cow::Owned(_)));
        assert_eq!(derived.radius, base.radius.md);
        assert_eq!(themed.ext::<Tokens>().radius, 99.0);
        // The override belongs to the copy; the host's Kit is unchanged.
        assert_eq!(base.ext::<Tokens>().radius, base.radius.md);
    }
}
