//! Types to assist with handling variance.

use core::{
    any::type_name,
    cmp::Ordering,
    fmt::{self, Debug},
    hash::{Hash, Hasher},
    marker::PhantomData,
    mem::MaybeUninit,
};

mod private {
    pub trait Sealed {}
}

/// Marker trait for variance types.
///
/// # Guarantees
///
/// Besides the guarantees that a given variance type provides, the following things are guaranteed:
///
/// * `size_of::<Self>() == 0`.
/// * `align_of::<Self>() == 1`.
/// * That `Self` is inhabited.
/// * That it is *always* valid to construct `Self` out of thin air.
pub unsafe trait Variance:
    Copy + Eq + Ord + Hash + Default + Debug + private::Sealed
{
}

/// Constructs some variance type.
#[inline(always)]
#[must_use]
#[track_caller]
pub const fn variance<V: Variance>() -> V {
    // Just some sanity checks so that, well, just in case.
    const { assert!(size_of::<V>() == 0) };
    const { assert!(align_of::<V>() == 1) };

    // SAFETY: We know that `V` is a ZST with an alignment of one,
    //         and that the `Variance` trait requires that it is
    //         always valid to construct an implementor out of thin air.
    unsafe { MaybeUninit::<V>::uninit().assume_init() }
}

macro_rules! variance {
    (
        $(

            $(#[$attr:meta])*
            pub struct $name:ident<$ty:ident>($inner:ty);

            $(#[$attr_fn:meta])*
            pub const fn $func_name:ident<$func_ty:ident>();
        )*
    ) => {
        $(
            $(#[$attr])*
            pub struct $name<$ty>(PhantomData<$inner>) where $ty: ?Sized;

            impl<$ty> $name<$ty>
            where
                $ty: ?Sized,
            {
                $(#[$attr_fn])*
                pub const fn new() -> $name<$ty> {
                    variance::<$name<$ty>>()
                }
            }

            $(#[$attr_fn])*
            pub const fn $func_name<$func_ty>() -> $name<$func_ty>
            where
                $func_ty: ?Sized,
            {
                variance::<$name<$func_ty>>()
            }

            impl<$ty> Clone for $name<$ty>
            where
                $ty: ?Sized,
            {
                #[inline(always)]
                fn clone(&self) -> $name<$ty> {
                    *self
                }
            }

            impl<$ty> Copy for $name<$ty>
            where
                $ty: ?Sized,
            {
            }

            impl<$ty> PartialEq for $name<$ty>
            where
                $ty: ?Sized,
            {
                #[inline(always)]
                fn eq(&self, _: &$name<$ty>) -> bool {
                    true
                }
            }

            impl<$ty> Eq for $name<$ty>
            where
                $ty: ?Sized,
            {
            }

            impl<$ty> PartialOrd for $name<$ty>
            where
                $ty: ?Sized,
            {
                #[inline(always)]
                fn partial_cmp(&self, _: &$name<$ty>) -> Option<Ordering> {
                    Some(Ordering::Equal)
                }
            }

            impl<$ty> Ord for $name<$ty>
            where
                $ty: ?Sized,
            {
                #[inline(always)]
                fn cmp(&self, _: &$name<$ty>) -> Ordering {
                    Ordering::Equal
                }
            }

            impl<$ty> Hash for $name<$ty>
            where
                $ty: ?Sized,
            {
                #[inline(always)]
                fn hash<H: Hasher>(&self, _: &mut H) {}
            }

            impl<$ty> Default for $name<$ty>
            where
                $ty: ?Sized,
            {
                #[inline(always)]
                fn default() -> $name<$ty> {
                    variance::<$name<$ty>>()
                }
            }

            impl<$ty> Debug for $name<$ty>
            where
                $ty: ?Sized,
            {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str(concat!(
                        stringify!($name),
                        "<",
                    ))?;
                    f.write_str(type_name::<$ty>())?;
                    f.write_str(">")?;

                    Ok(())
                }
            }

            impl<$ty> private::Sealed for $name<$ty>
            where
                $ty: ?Sized,
            {
            }

            unsafe impl<$ty> Variance for $name<$ty>
            where
                $ty: ?Sized,
            {
            }
        )*
    };
}

// TODO: Write more detailed documentation.
variance! {
    /// A variance type that is covariant over `T`.
    #[repr(transparent)]
    pub struct Covariant<T>(fn() -> T);
    /// Constructs a type that is covariant over `T`.
    #[inline(always)]
    #[must_use]
    #[track_caller]
    pub const fn covariant<T>();

    /// A variance type that is contravariant over `T`.
    #[repr(transparent)]
    pub struct Contravariant<T>(fn(T));
    /// Constructs a type that is contravariant over `T`.
    #[inline(always)]
    #[must_use]
    #[track_caller]
    pub const fn contravariant<T>();

    /// A variance type that is invariant over `T`.
    #[repr(transparent)]
    pub struct Invariant<T>(fn(T) -> T);
    /// Constructs a type that is invariant over `T`.
    #[inline(always)]
    #[must_use]
    #[track_caller]
    pub const fn invariant<T>();
}
