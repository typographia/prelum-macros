//! The table macros.
//!
//! TeX's tables are parallel: a variant, the name it is bound to and the
//! slice that lists every variant, written three times and kept in step by
//! hand.  One list is enough.  These macros take that list and write the
//! three out, so the compiler is what keeps them in step.
//!
//! They are a separate crate so that the engine crates depend on the macro
//! rather than on a second copy of every table, and so that the macros can
//! grow into the rule macros without touching the engine's dependencies.
//!
//! Nothing here runs: the macros expand to plain Rust, and the crate has no
//! dependencies of its own, so it costs nothing at run time and nothing in
//! the wasm build.

/// An enum whose variants each carry a name, with `ALL` and `name()` written
/// from the same list.
///
/// The variant list is the table: `ALL` is the variants in that order, and
/// `name()` maps each variant to its literal.  Doc comments on a variant are
/// kept, so the generated enum documents itself.
///
/// ```
/// prelum_macros::named_enum! {
///     /// A colour.
///     #[derive(Clone, Copy, PartialEq, Eq, Debug)]
///     pub enum Colour {
///         Red => b"red",
///         Green => b"green",
///     }
/// }
///
/// assert_eq!(Colour::ALL.len(), 2);
/// assert_eq!(Colour::Green.name(), b"green");
/// ```
#[macro_export]
macro_rules! named_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident => $text:literal,
            )*
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $(
                $(#[$variant_meta])*
                $variant,
            )*
        }

        impl $name {
            /// Every variant, in the order the table lists them.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            /// The name the variant is bound to: the one the eqtb knows it
            /// by, and the one TeX prints when it shows the meaning.
            #[must_use]
            pub const fn name(self) -> &'static [u8] {
                match self {
                    $(Self::$variant => $text,)*
                }
            }
        }
    };
}
