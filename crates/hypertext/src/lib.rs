//! A blazing fast type checked HTML macro crate.
//!
//! # Features
//!
//! ## Speed
//!
//! The macros generate code that is as fast as writing HTML to a string by
//! hand, and intelligently combines what would be multiple `push_str` calls
//! into one if there is no dynamic content between them.
//!
//! The entire crate is `#![no_std]` compatible, and allocation is completely
//! optional (via [`maud::simple!`] and [`rsx::simple!`]) if you don't use any
//! dynamic content.
//!
//! The crate gives extreme importance to lazy rendering and minimizing
//! allocation, so it will only render the HTML to a string when you finally
//! call [`.render()`][RenderableExt::render] at the end. This makes composing
//! nested HTML elements extremely cheap.
//!
//! ## Type-Checking
//!
//! All macro invocations are validated at compile time, so you can't ever
//! misspell an element/attribute, use an element or attribute that doesn't
//! exist, use an attribute on an element that doesn't support it, or
//! accidentally use [void elements](validation::Void) as [normal
//! elements](validation::Normal) or vice versa.
//!
//! More details on how this works can be found in the [`validation`
//! module-level documentation](validation).
//!
//! # Example
//!
//! ```
//! use hypertext::prelude::*;
//! # use hypertext::{Lazy, context::{AttributeValue, Node}, Buffer, validation::{Attribute, Element, ElementKind, Normal}};
//!
//! # let maud_result =
//! maud! {
//!     div #main title="Main Div" {
//!         h1 .important.blue {
//!             "Hello, world!"
//!         }
//!
//!         @for i in 1..=3 {
//!             p #(i) style="background: gray"[i % 2 == 0] {
//!                 "This is paragraph number " (i)
//!             }
//!         }
//!     }
//! }
//! # .render();
//!
//! // or alternatively:
//!
//! # let rsx_result =
//! rsx! {
//!     <div id="main" title="Main Div">
//!         <h1 class="important blue">"Hello, world!"</h1>
//!         @for i in 1..=3 {
//!             <p id=(i) style="background: gray"[i % 2 == 0]>
//!                 "This is paragraph number " (i)
//!             </p>
//!        }
//!     </div>
//! }
//! # .render();
//!
//! // expands to:
//!
//! # assert_eq!(maud_result, rsx_result);
//! # assert_eq!(maud_result,
//! Lazy::<_, Node>::dangerously_create(move |buffer: &mut Buffer| {
//!     const _: fn() = || {
//!         use hypertext_elements::*;
//!         fn check_element<K: ElementKind>(_: impl Element<Kind = K>) {}
//!     
//!         check_element::<Normal>(h1);
//!         let _: Attribute = <h1>::class;
//!         check_element::<Normal>(p);
//!         let _: Attribute = <p>::class;
//!         check_element::<Normal>(div);
//!         let _: Attribute = <div>::id;
//!         let _: Attribute = <div>::title;
//!     };
//!     buffer
//!         .dangerously_get_string()
//!         .push_str(r#"<div id="main" title="Main Div">"#);
//!     {
//!         buffer
//!             .dangerously_get_string()
//!             .push_str(r#"<h1 class="important blue">Hello, world!</h1>"#);
//!         for i in 1..=3 {
//!             buffer.dangerously_get_string().push_str(r#"<p id=""#);
//!             i.render_to(buffer.with_context::<AttributeValue>());
//!             buffer.dangerously_get_string().push_str(r#"""#);
//!             if i % 2 == 0 {
//!                 buffer
//!                     .dangerously_get_string()
//!                     .push_str(r#" style="background: gray""#);
//!             }
//!             buffer
//!                 .dangerously_get_string()
//!                 .push_str(">This is paragraph number ");
//!             i.render_to(buffer.with_context::<Node>());
//!             buffer.dangerously_get_string().push_str("</p>");
//!         }
//!     }
//!     buffer.dangerously_get_string().push_str("</div>");
//! })
//! # .render());
//! ```

#![no_std]
#![warn(clippy::missing_inline_in_public_items)]
#![cfg_attr(all(docsrs, not(doctest)), expect(internal_features))]
#![cfg_attr(all(docsrs, not(doctest)), feature(rustdoc_internals, doc_cfg))]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod context;
mod macros;
pub mod prelude;
#[cfg(feature = "alloc")]
mod renderable;
pub mod validation;
#[cfg(any(
    feature = "actix-web",
    feature = "axum",
    feature = "ntex",
    feature = "poem",
    feature = "rocket",
    feature = "salvo",
    feature = "warp"
))]
mod web_frameworks;

use core::{
    fmt::{self, Debug, Display, Formatter},
    marker::PhantomData,
};

pub use bon::{self, Builder};

use self::context::{
    AttributeValue, Attributes, Context, Html, MathMl, MathMlNode, Node, NodeKind, Svg, SvgNode,
};
pub use self::macros::*;
#[cfg(feature = "alloc")]
pub use self::renderable::*;

/// A raw pre-escaped string.
///
/// For [`Raw<T, Node>`] (a.k.a. [`Raw<T>`]), this must contain complete HTML
/// nodes. If rendering string-like types, the value must escape `&` to `&amp;`,
/// `<` to `&lt;`, and `>` to `&gt;`.
///
/// For [`Raw<T, AttributeValue>`] (a.k.a. [`RawAttribute<T>`]), this must
/// contain an attribute value which will eventually be surrounded by double
/// quotes. The value must escape `&` to `&amp;`, `<` to `&lt;`, `>` to `&gt;`,
/// and `"` to `&quot;`.
///
/// For [`Raw<T, Attributes>`] (a.k.a. [`RawAttributes<T>`]), this must contain
/// complete attributes as written inside an opening tag, each preceded by a
/// space.
///
/// This is useful for rendering raw HTML, but should be used with caution
/// as it can lead to XSS vulnerabilities if used incorrectly. If you are
/// unsure, render the string itself, as its [`Renderable`] implementation will
/// escape any dangerous characters.
///
/// # Example
///
/// ```
/// use hypertext::{Raw, prelude::*};
///
/// fn get_some_html() -> String {
///     // get html from some source, such as a CMS
///     "<h2>Some HTML from the CMS</h2>".into()
/// }
///
/// assert_eq!(
///     maud! {
///         h1 { "My Document!" }
///         // XSS SAFETY: The CMS sanitizes the HTML before returning it.
///         (Raw::dangerously_create(get_some_html()))
///     }
///     .render()
///     .as_inner(),
///     "<h1>My Document!</h1><h2>Some HTML from the CMS</h2>"
/// )
/// ```
#[derive(Clone, Copy, Default, Hash)]
pub struct Raw<T, C = Node> {
    inner: T,
    context: PhantomData<C>,
}

impl<T: AsRef<str>, C: Context> Raw<T, C> {
    /// Creates a new [`Raw`] from the given string.
    ///
    /// It is recommended to add a `// XSS SAFETY` comment above the usage of
    /// this function to indicate why it is safe to directly use the
    /// contained raw HTML.
    #[inline]
    pub const fn dangerously_create(value: T) -> Self {
        Self {
            inner: value,
            context: PhantomData,
        }
    }

    /// Extracts the inner value.
    #[inline]
    pub const fn into_inner(self) -> T {
        // SAFETY: `Raw<T, C>` has exactly one non-zero-sized field, which is
        // `inner`.
        unsafe { const_precise_live_drops_hack!(self.inner) }
    }

    /// Gets a reference to the inner value.
    #[inline]
    pub const fn as_inner(&self) -> &T {
        &self.inner
    }

    /// Gets a reference to the inner value as an [`&str`][str].
    #[inline]
    pub fn as_str(&self) -> &str {
        self.inner.as_ref()
    }
}

impl<T: AsRef<str>, K: NodeKind> Raw<T, Node<K>> {
    /// Converts the [`Raw<T>`] into a [`Rendered<T, K>`].
    #[inline]
    #[must_use]
    pub const fn rendered(self) -> Rendered<T, K> {
        Rendered::new(self.into_inner())
    }
}

impl<T: AsRef<str> + PartialEq<U>, C: Context, U: AsRef<str>> PartialEq<Raw<U, C>> for Raw<T, C> {
    #[inline]
    fn eq(&self, other: &Raw<U, C>) -> bool {
        self.inner == other.inner
    }
}

impl<T: AsRef<str> + Eq, C: Context> Eq for Raw<T, C> {}

impl<T: AsRef<str>, C: Context> Debug for Raw<T, C> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Raw").field(&self.inner.as_ref()).finish()
    }
}

/// A raw pre-escaped attribute value.
///
/// This is a type alias for [`Raw<T, AttributeValue>`].
pub type RawAttribute<T> = Raw<T, AttributeValue>;

/// A raw pre-escaped list of attributes.
///
/// This is a type alias for [`Raw<T, Attributes>`].
pub type RawAttributes<T> = Raw<T, Attributes>;

/// A raw pre-escaped SVG node string.
///
/// This is a type alias for [`Raw<T, SvgNode>`].
pub type RawSvg<T> = Raw<T, SvgNode>;

/// A raw pre-escaped MathML node string.
///
/// This is a type alias for [`Raw<T, MathMlNode>`].
pub type RawMathMl<T> = Raw<T, MathMlNode>;

/// A rendered node string.
///
/// This type is returned by [`RenderableExt::render`] ([`Rendered<String,
/// K>`]), as well as [`Raw<T, Node<K>>::rendered`] ([`Rendered<T, K>`]).
///
/// This type intentionally does **not** implement [`Renderable`] to discourage
/// anti-patterns such as rendering to a string then embedding that HTML string
/// into another page. To do this, you should use [`RenderableExt::memoize`], or
/// use [`Raw`] directly.
#[derive(Clone, Copy, Default, Hash)]
pub struct Rendered<T, K = Html>(T, PhantomData<K>);

impl<T, K: NodeKind> Rendered<T, K> {
    #[inline]
    const fn new(value: T) -> Self {
        Self(value, PhantomData)
    }

    /// Extracts the inner value.
    #[inline]
    pub const fn into_inner(self) -> T {
        // SAFETY: `Rendered<T, K>` has only one non-zero-sized field, which is
        // `0`.
        unsafe { const_precise_live_drops_hack!(self.0) }
    }

    /// Gets a reference to the inner value.
    #[inline]
    pub const fn as_inner(&self) -> &T {
        &self.0
    }
}

impl<T: PartialEq<U>, U, K: NodeKind> PartialEq<Rendered<U, K>> for Rendered<T, K> {
    #[inline]
    fn eq(&self, other: &Rendered<U, K>) -> bool {
        self.0 == other.0
    }
}

impl<T: Eq, K: NodeKind> Eq for Rendered<T, K> {}

/// A rendered SVG node string.
///
/// This is a type alias for [`Rendered<T, Svg>`].
pub type RenderedSvg<T> = Rendered<T, Svg>;

/// A rendered MathML node string.
///
/// This is a type alias for [`Rendered<T, MathMl>`].
pub type RenderedMathMl<T> = Rendered<T, MathMl>;

impl<T: Debug, K: NodeKind> Debug for Rendered<T, K> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Rendered").field(&self.0).finish()
    }
}

/// Writes the rendered markup verbatim.
impl<T: Display, K: NodeKind> Display for Rendered<T, K> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Workaround for [`const_precise_live_drops`](https://github.com/rust-lang/rust/issues/73255) being unstable.
///
/// # Safety
///
/// - `$self` must be a struct with exactly 1 non-zero-sized field
/// - `$field` must be the name/index of that field
macro_rules! const_precise_live_drops_hack {
    ($self:ident. $field:tt) => {{
        let this = core::mem::ManuallyDrop::new($self);
        (&raw const (*(&raw const this).cast::<Self>()).$field).read()
    }};
}
use const_precise_live_drops_hack;
