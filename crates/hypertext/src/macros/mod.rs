pub mod attribute;
pub mod html;
pub mod mathml;
pub mod maud;
#[cfg(feature = "alloc")]
mod renderable;
pub mod rsx;
pub mod svg;

/// Generates simple implementations of the builder methods
/// for a type implementing `Default`.
///
/// # Example
///
/// ```
/// use hypertext::{Buffer, DefaultBuilder, Lazy, prelude::*};
///
/// #[renderable(builder = DefaultBuilder)]
/// #[derive(Default)]
/// fn component<'a>(
///     id: &'a str,
///     tabindex: u32,
///     children: Lazy<fn(&mut Buffer)>,
/// ) -> impl Renderable {
///     rsx! {
///         <div id=(id) tabindex=(tabindex)>
///             (children)
///         </div>
///     }
/// }
/// ```
///
/// Expands to:
///
/// ```ignore
/// impl<'a> Component<'a> {
///     fn builder() -> Self {
///         Self::default()
///     }
///
///     fn build(self) -> Self {
///         self
///     }
///
///     #[must_use]
///     fn id(mut self, id: &'a str) -> Self {
///         self.id = id;
///         self
///     }
///
///     #[must_use]
///     fn tabindex(mut self, tabindex: u32) -> Self {
///         self.tabindex = tabindex;
///         self
///     }
///
///     #[must_use]
///     fn children(mut self, children: Lazy<fn(&mut Buffer)>) -> Self {
///         self.children = children;
///         self
///     }
/// }
/// ```
pub use hypertext_macros::DefaultBuilder;
/// Generates an attribute value, returning a
/// [`LazyAttribute`](crate::LazyAttribute).
///
/// # Example
///
/// ```
/// use hypertext::prelude::*;
///
/// let attr = attribute! { "x" @for i in 0..5 { (i) } };
///
/// assert_eq!(
///     maud! { div title=attr { "Hi!" } }.render().as_inner(),
///     r#"<div title="x01234">Hi!</div>"#
/// );
/// ```
#[cfg(feature = "alloc")]
#[cfg_attr(all(docsrs, not(doctest)), doc(cfg(feature = "alloc")))]
pub use hypertext_macros::attribute;
/// Alias for [`rsx!`] that avoids the Dioxus CLI `rsx!` name collision.
///
/// See [`mod@html`] for details.
#[cfg(feature = "alloc")]
#[cfg_attr(all(docsrs, not(doctest)), doc(cfg(feature = "alloc")))]
pub use hypertext_macros::html;
/// Generates HTML using Maud syntax, returning a [`Lazy`](crate::Lazy).
///
/// Note that this is not a complete 1:1 port of [Maud](https://maud.lambda.xyz)'s
/// syntax as it is stricter in some cases to prevent anti-patterns.
///
/// Some key differences are:
/// - `#` ([`id`](crate::validation::attributes::GlobalAttributes::id)
///   shorthand), if present, must be the first attribute.
/// - `.` ([`class`](crate::validation::attributes::GlobalAttributes::class)
///   shorthand), if present, come after `#` (if present) and before other
///   attributes.
///
/// Additionally, the `DOCTYPE` constant present in maud is replaced
/// with a new `!DOCTYPE` syntax, which will render `<!DOCTYPE html>` in its
/// place.
///
/// # Optional Attributes
///
/// Attributes can be made conditional using a `[condition]` toggle suffix.
/// When the condition is `false`, the attribute is omitted entirely.
///
/// ## Boolean (empty) attributes
///
/// Use `attr[condition]` to include a boolean attribute only when `condition`
/// is `true`:
///
/// ```
/// use hypertext::prelude::*;
///
/// let is_checked = true;
/// let is_disabled = false;
///
/// assert_eq!(
///     maud! {
///         input checked[is_checked] disabled[is_disabled];
///     }
///     .render()
///     .as_inner(),
///     r#"<input checked>"#
/// );
/// ```
///
/// ## Attributes with values
///
/// Use `attr="value"[condition]` to include an attribute with a value only
/// when `condition` is `true`:
///
/// ```
/// use hypertext::prelude::*;
///
/// let highlighted = true;
///
/// assert_eq!(
///     maud! {
///         p style="background: yellow"[highlighted] { "text" }
///     }
///     .render()
///     .as_inner(),
///     r#"<p style="background: yellow">text</p>"#
/// );
/// ```
///
/// ## `Option`al attributes
///
/// Use `attr=[expr]` (where `expr` evaluates to an `Option`) to include an
/// attribute only when the value is `Some`:
///
/// ```
/// use hypertext::prelude::*;
///
/// let title = Some::<&str>("Hello");
/// let label = None::<&str>;
///
/// assert_eq!(
///     maud! {
///         div title=[title] aria-label=[label] { "content" }
///     }
///     .render()
///     .as_inner(),
///     r#"<div title="Hello">content</div>"#
/// );
/// ```
///
/// ## Optional classes
///
/// The `.class` shorthand also supports `[condition]` and `=[option_expr]`
/// suffixes:
///
/// ```
/// use hypertext::prelude::*;
///
/// let active = true;
/// let extra = Some::<&str>("highlighted");
///
/// assert_eq!(
///     maud! {
///         div .base .active[active] .[extra] { "content" }
///     }
///     .render()
///     .as_inner(),
///     r#"<div class="base active highlighted">content</div>"#
/// );
/// ```
///
/// # Spreading Attributes
///
/// A parenthesized expression in attribute position spreads a list of
/// attributes into the element, which is how attributes whose names are only
/// known at runtime can be rendered. The expression must implement
/// [`Renderable<Attributes>`](crate::Renderable), which is implemented for
/// [`NamedAttribute`](crate::NamedAttribute), as well as for slices, arrays,
/// [`Vec`](alloc::vec::Vec)s, [`Option`]s and tuples of it:
///
/// ```
/// use hypertext::{NamedAttribute, prelude::*};
///
/// let attrs = [
///     NamedAttribute::new("data-id", "42"),
///     NamedAttribute::new("data-label", "Answer"),
/// ];
///
/// assert_eq!(
///     maud! { div.card (attrs) title="Card" { "content" } }
///         .render()
///         .as_inner(),
///     r#"<div class="card" data-id="42" data-label="Answer" title="Card">content</div>"#,
/// );
/// ```
///
/// Attributes are rendered in the order they are written, so a spread does not
/// override the attributes written before it: duplicate attributes are rendered
/// as-is, and browsers use the first occurrence.
///
/// Unlike attributes written out in the macro, spread attribute names cannot be
/// checked against the element at compile time, and are instead validated while
/// rendering. See [`AttributesBuffer`](crate::AttributesBuffer) for the exact
/// rules, and for how to implement
/// [`Renderable<Attributes>`](crate::Renderable) for your own types.
///
/// For more details on the rest of Maud's syntax, see the [Maud Book](https://maud.lambda.xyz).
///
/// # Example
///
/// ```
/// use hypertext::prelude::*;
///
/// let name = "Alice";
///
/// assert_eq!(
///     maud! {
///         div #profile title="Profile" {
///             h1 { (name) }
///        }
///     }
///     .render()
///     .as_inner(),
///     r#"<div id="profile" title="Profile"><h1>Alice</h1></div>"#
/// );
/// ```
#[cfg(feature = "alloc")]
#[cfg_attr(all(docsrs, not(doctest)), doc(cfg(feature = "alloc")))]
pub use hypertext_macros::maud;
/// Generates HTML using RSX syntax, returning a [`Lazy`](crate::Lazy).
///
/// # Optional Attributes
///
/// Attributes can be made conditional using a `[condition]` toggle suffix.
/// When the condition is `false`, the attribute is omitted entirely.
///
/// ## Boolean (empty) attributes
///
/// Use `attr[condition]` to include a boolean attribute only when `condition`
/// is `true`:
///
/// ```
/// use hypertext::prelude::*;
///
/// let is_checked = true;
/// let is_disabled = false;
///
/// assert_eq!(
///     rsx! {
///         <input checked[is_checked] disabled[is_disabled] />
///     }
///     .render()
///     .as_inner(),
///     r#"<input checked>"#
/// );
/// ```
///
/// ## Attributes with values
///
/// Use `attr="value"[condition]` to include an attribute with a value only
/// when `condition` is `true`:
///
/// ```
/// use hypertext::prelude::*;
///
/// let highlighted = true;
///
/// assert_eq!(
///     rsx! {
///         <p style="background: yellow"[highlighted]>"text"</p>
///     }
///     .render()
///     .as_inner(),
///     r#"<p style="background: yellow">text</p>"#
/// );
/// ```
///
/// ## `Option`al attributes
///
/// Use `attr=[expr]` (where `expr` evaluates to an `Option`) to include an
/// attribute only when the value is `Some`:
///
/// ```
/// use hypertext::prelude::*;
///
/// let title = Some::<&str>("Hello");
/// let label = None::<&str>;
///
/// assert_eq!(
///     rsx! {
///         <div title=[title] aria-label=[label]>"content"</div>
///     }
///     .render()
///     .as_inner(),
///     r#"<div title="Hello">content</div>"#
/// );
/// ```
///
/// # Spreading Attributes
///
/// A parenthesized expression in attribute position spreads a list of
/// attributes into the element, which is how attributes whose names are only
/// known at runtime can be rendered. The expression must implement
/// [`Renderable<Attributes>`](crate::Renderable), which is implemented for
/// [`NamedAttribute`](crate::NamedAttribute), as well as for slices, arrays,
/// [`Vec`](alloc::vec::Vec)s, [`Option`]s and tuples of it:
///
/// ```
/// use hypertext::{NamedAttribute, prelude::*};
///
/// let attrs = [
///     NamedAttribute::new("data-id", "42"),
///     NamedAttribute::new("data-label", "Answer"),
/// ];
///
/// assert_eq!(
///     rsx! { <div class="card" (attrs) title="Card">"content"</div> }
///         .render()
///         .as_inner(),
///     r#"<div class="card" data-id="42" data-label="Answer" title="Card">content</div>"#,
/// );
/// ```
///
/// Attributes are rendered in the order they are written, so a spread does not
/// override the attributes written before it: duplicate attributes are rendered
/// as-is, and browsers use the first occurrence.
///
/// Unlike attributes written out in the macro, spread attribute names cannot be
/// checked against the element at compile time, and are instead validated while
/// rendering. See [`AttributesBuffer`](crate::AttributesBuffer) for the exact
/// rules, and for how to implement
/// [`Renderable<Attributes>`](crate::Renderable) for your own types.
///
/// # Examples
///
/// ```
/// use hypertext::prelude::*;
///
/// let name = "Alice";
///
/// assert_eq!(
///     rsx! {
///         <div id="profile" title="Profile">
///             <h1>(name)</h1>
///         </div>
///     }
///     .render()
///     .as_inner(),
///     r#"<div id="profile" title="Profile"><h1>Alice</h1></div>"#
/// );
/// ```
#[cfg(feature = "alloc")]
#[cfg_attr(all(docsrs, not(doctest)), doc(cfg(feature = "alloc")))]
pub use hypertext_macros::rsx;

#[cfg(feature = "alloc")]
pub use self::renderable::*;
