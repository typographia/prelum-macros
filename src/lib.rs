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
    // The same table, with a personality mask per entry: `[pdftex]`,
    // `[xetex]` or `[luatex]` after the name marks a name only that engine
    // binds (docs/08 F1).  An entry with no bracket belongs to every
    // personality.  The mask is written from the same list as `ALL` and
    // `name()`, so the three cannot drift.
    (
        $(#[$meta:meta])*
        @mask
        $vis:vis enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident => $text:literal $( [$($flag:ident),+] )?,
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

            /// The name the variant is bound to.
            #[must_use]
            pub const fn name(self) -> &'static [u8] {
                match self {
                    $(Self::$variant => $text,)*
                }
            }

            /// Which personalities bind this name.
            #[must_use]
            pub const fn mask(self) -> PrimitiveMask {
                match self {
                    $(Self::$variant => $crate::__personality_mask!($($($flag),+)?),)*
                }
            }
        }
    };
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

/// The mask bits one flag list names, for [`named_enum!`]'s `@mask` arm.
///
/// The flags are the identifiers `pdftex`, `xetex` and `luatex`; the
/// constants they name live in the crate that owns the table
/// (`PrimitiveMask::PDFTEX` and friends), so this macro spells them and the
/// compiler checks the call site.
#[macro_export]
#[doc(hidden)]
macro_rules! __personality_mask {
    () => {
        PrimitiveMask::ALL
    };
    (pdftex) => {
        PrimitiveMask::PDFTEX
    };
    (xetex) => {
        PrimitiveMask::XETEX
    };
    (luatex) => {
        PrimitiveMask::LUATEX
    };
    (xetex, luatex) => {
        PrimitiveMask::XETEX.or(PrimitiveMask::LUATEX)
    };
    (pdftex, xetex) => {
        PrimitiveMask::PDFTEX.or(PrimitiveMask::XETEX)
    };
    (pdftex, luatex) => {
        PrimitiveMask::PDFTEX.or(PrimitiveMask::LUATEX)
    };
    (pdftex, xetex, luatex) => {
        PrimitiveMask::PDFTEX
            .or(PrimitiveMask::XETEX)
            .or(PrimitiveMask::LUATEX)
    };
}

