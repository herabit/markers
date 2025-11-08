//! Type level functions, or, rather, mappings between types.

#![allow(type_alias_bounds)]

use crate::variance::{Covariant, covariant};
use core::{
    any::type_name,
    cmp::Ordering,
    fmt::{self, Debug},
    hash::{Hash, Hasher},
    marker::PhantomData,
    ptr::NonNull,
};

/// A type level mapping of one type to another.
///
/// # Properties
///
/// Mappings have the following properties given the inputs `A` and `B`:
pub trait Map<Input: ?Sized> {
    type Output: ?Sized;
}

/// Calls the type level mapping `M` with input `I` through [`Map`].
pub type Call<M, I>
where
    M: ?Sized + Map<I>,
    I: ?Sized,
= <M as Map<I>>::Output;

/// A type level mapping that is inversible.
///
/// # Properties
///
/// Inversible mappings have the following properties given the inputs `A` and `B`.
pub trait InvMap<Output: ?Sized>: Map<Self::Input, Output = Output> {
    type Input: ?Sized;
}

/// Inverses the result of the `Call<M, I>` type level mapping through [`InvMap`].
pub type Uncall<M, O>
where
    M: ?Sized + InvMap<O>,
    O: ?Sized,
= <M as InvMap<O>>::Input;

/// A type level injective mapping of one type to another.
///
/// You cannot implement this trait yourself.
pub trait InjMap<Input: ?Sized>:
    Map<Input, Output = Self::Mapped> + InvMap<Self::Mapped, Input = Input>
{
    /// The mapped type.
    type Mapped: ?Sized;
}

// We're keeping this local.
impl<M, I, O> InjMap<I> for M
where
    M: ?Sized + Map<I, Output = O> + InvMap<O, Input = I>,
    I: ?Sized,
    O: ?Sized,
{
    type Mapped = O;
}

/// Attains the mapped type of the type level mapping `M`
/// through [`InjMap`] rather than [`Map`].
pub type CallInj<M, I>
where
    M: ?Sized + InjMap<I>,
    I: ?Sized,
= <M as InjMap<I>>::Mapped;

/// A trait that mainly exists to assist type inference. This is for types that can have some
/// type level mapping that is a "constructor".
pub trait HasMap {
    /// The input that is used to created `Self` with `Self::Map`.
    type Input: ?Sized;

    /// The type level mapping that creates `Self` when supplied a `Self::Input`.
    type Map: ?Sized + InjMap<Self::Input, Mapped = Self>;
}

// The unit type will be an indentity element.
impl<I> Map<I> for ()
where
    I: ?Sized,
{
    type Output = I;
}

impl<O> InvMap<O> for ()
where
    O: ?Sized,
{
    type Input = O;
}

// We're just using the impl details for `F`.
impl<F, I> Map<I> for PhantomData<F>
where
    F: ?Sized + Map<I>,
    I: ?Sized,
{
    type Output = Call<F, I>;
}

impl<F, O> InvMap<O> for PhantomData<F>
where
    F: ?Sized + InvMap<O>,
    O: ?Sized,
{
    type Input = Uncall<F, O>;
}

/// A type level mapping that reverses a mapping.
#[repr(transparent)]
pub struct Rev<F: ?Sized>(Covariant<F>);

impl<F: ?Sized> Rev<F> {
    #[inline(always)]
    #[must_use]
    pub const fn new() -> Rev<F> {
        Rev(covariant())
    }
}

impl<F: ?Sized> Clone for Rev<F> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<F: ?Sized> Copy for Rev<F> {}

impl<F: ?Sized> Default for Rev<F> {
    #[inline(always)]
    fn default() -> Rev<F> {
        Rev::new()
    }
}

impl<F: ?Sized> PartialEq for Rev<F> {
    #[inline(always)]
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<F: ?Sized> Eq for Rev<F> {}

impl<F: ?Sized> PartialOrd for Rev<F> {
    #[inline(always)]
    fn partial_cmp(&self, _: &Self) -> Option<Ordering> {
        Some(Ordering::Equal)
    }
}

impl<F: ?Sized> Ord for Rev<F> {
    #[inline(always)]
    fn cmp(&self, _: &Self) -> Ordering {
        Ordering::Equal
    }
}

impl<F: ?Sized> Hash for Rev<F> {
    #[inline(always)]
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

impl<F: ?Sized> Debug for Rev<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Rev<")?;
        f.write_str(type_name::<F>())?;
        f.write_str(">")?;

        Ok(())
    }
}

impl<F, I> Map<I> for Rev<F>
where
    F: ?Sized + InvMap<I>,
    I: ?Sized,
{
    type Output = Uncall<F, I>;
}

impl<F, O> InvMap<O> for Rev<F>
where
    F: ?Sized + InjMap<O>,
    O: ?Sized,
{
    type Input = <F as InjMap<O>>::Mapped;
}

/// A type level mapping that wraps some type in a `const` pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Ptr;

impl<T> Map<T> for Ptr
where
    T: ?Sized,
{
    type Output = *const T;
}

impl<T> InvMap<*const T> for Ptr
where
    T: ?Sized,
{
    type Input = T;
}

impl<T> HasMap for *const T
where
    T: ?Sized,
{
    type Input = T;
    type Map = Ptr;
}

/// A type level mapping that wraps some type in a `mut` pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PtrMut;

impl<T> Map<T> for PtrMut
where
    T: ?Sized,
{
    type Output = *mut T;
}

impl<T> InvMap<*mut T> for PtrMut
where
    T: ?Sized,
{
    type Input = T;
}

impl<T> HasMap for *mut T
where
    T: ?Sized,
{
    type Input = T;
    type Map = PtrMut;
}

/// A type level mapping that wraps some type in a [`NonNull`] pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PtrNonNull;

impl<T> Map<T> for PtrNonNull
where
    T: ?Sized,
{
    type Output = NonNull<T>;
}

impl<T> InvMap<NonNull<T>> for PtrNonNull
where
    T: ?Sized,
{
    type Input = T;
}

impl<T> HasMap for NonNull<T>
where
    T: ?Sized,
{
    type Input = T;
    type Map = PtrNonNull;
}

/// A type level mapping that wraps some type in a reference.
#[repr(transparent)]
pub struct Ref<'a>(Covariant<&'a ()>);

impl<'a> Ref<'a> {
    #[inline(always)]
    #[must_use]
    pub const fn new() -> Ref<'a> {
        Ref(covariant())
    }
}

impl<'a> Clone for Ref<'a> {
    #[inline(always)]
    fn clone(&self) -> Ref<'a> {
        *self
    }
}

impl<'a> Copy for Ref<'a> {}

impl<'a> Default for Ref<'a> {
    #[inline(always)]
    fn default() -> Ref<'a> {
        Ref::new()
    }
}

impl<'a> PartialEq for Ref<'a> {
    #[inline(always)]
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<'a> Eq for Ref<'a> {}

impl<'a> PartialOrd for Ref<'a> {
    #[inline(always)]
    fn partial_cmp(&self, _: &Self) -> Option<Ordering> {
        Some(Ordering::Equal)
    }
}

impl<'a> Ord for Ref<'a> {
    #[inline(always)]
    fn cmp(&self, _: &Self) -> Ordering {
        Ordering::Equal
    }
}

impl<'a> Hash for Ref<'a> {
    #[inline(always)]
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

impl<'a> Debug for Ref<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ref")
    }
}

impl<'a, T> Map<T> for Ref<'a>
where
    T: ?Sized + 'a,
{
    type Output = &'a T;
}

impl<'a, T> InvMap<&'a T> for Ref<'a>
where
    T: ?Sized + 'a,
{
    type Input = T;
}

impl<'a, T> HasMap for &'a T
where
    T: ?Sized + 'a,
{
    type Input = T;
    type Map = Ref<'a>;
}

/// A type level mapping that wraps some type in a reference.
#[repr(transparent)]
pub struct RefMut<'a>(Covariant<&'a ()>);

impl<'a> RefMut<'a> {
    #[inline(always)]
    #[must_use]
    pub const fn new() -> RefMut<'a> {
        RefMut(covariant())
    }
}

impl<'a> Clone for RefMut<'a> {
    #[inline(always)]
    fn clone(&self) -> RefMut<'a> {
        *self
    }
}

impl<'a> Copy for RefMut<'a> {}

impl<'a> Default for RefMut<'a> {
    #[inline(always)]
    fn default() -> RefMut<'a> {
        RefMut::new()
    }
}

impl<'a> PartialEq for RefMut<'a> {
    #[inline(always)]
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<'a> Eq for RefMut<'a> {}

impl<'a> PartialOrd for RefMut<'a> {
    #[inline(always)]
    fn partial_cmp(&self, _: &Self) -> Option<Ordering> {
        Some(Ordering::Equal)
    }
}

impl<'a> Ord for RefMut<'a> {
    #[inline(always)]
    fn cmp(&self, _: &Self) -> Ordering {
        Ordering::Equal
    }
}

impl<'a> Hash for RefMut<'a> {
    #[inline(always)]
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

impl<'a> Debug for RefMut<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RefMut")
    }
}

impl<'a, T> Map<T> for RefMut<'a>
where
    T: ?Sized + 'a,
{
    type Output = &'a mut T;
}

impl<'a, T> InvMap<&'a mut T> for RefMut<'a>
where
    T: ?Sized + 'a,
{
    type Input = T;
}

impl<'a, T> HasMap for &'a mut T
where
    T: ?Sized + 'a,
{
    type Input = T;
    type Map = RefMut<'a>;
}

/// Type level mapping that wraps some type in a slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Slice;

impl<T> Map<T> for Slice {
    type Output = [T];
}

impl<T> InvMap<[T]> for Slice {
    type Input = T;
}

impl<T> HasMap for [T] {
    type Input = T;
    type Map = Slice;
}

/// Type level mapping that wraps some type in an array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Array<const N: usize>;

impl<T, const N: usize> Map<T> for Array<N> {
    type Output = [T; N];
}

impl<T, const N: usize> InvMap<[T; N]> for Array<N> {
    type Input = T;
}

impl<T, const N: usize> HasMap for [T; N] {
    type Input = T;
    type Map = Array<N>;
}

/// Type level mapping that wraps a given type in an [`Option`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct OptionMap;

impl<T> Map<T> for OptionMap {
    type Output = Option<T>;
}

impl<T> InvMap<Option<T>> for OptionMap {
    type Input = T;
}

impl<T> HasMap for Option<T> {
    type Input = T;
    type Map = OptionMap;
}

/// Type level mapping that wraps a given type in a [`Result`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ResultMap;

impl<T, E> Map<(T, E)> for ResultMap {
    type Output = Result<T, E>;
}

impl<T, E> InvMap<Result<T, E>> for ResultMap {
    type Input = (T, E);
}

impl<T, E> HasMap for Result<T, E> {
    type Input = (T, E);
    type Map = ResultMap;
}

/// A type level mapping that wraps a type in a [`Box`](::alloc::boxed::Box).
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct BoxMap;

#[cfg(feature = "alloc")]
const _: () = {
    use alloc::boxed::Box;

    impl<T> Map<T> for BoxMap
    where
        T: ?Sized,
    {
        type Output = Box<T>;
    }

    impl<T> InvMap<Box<T>> for BoxMap
    where
        T: ?Sized,
    {
        type Input = T;
    }

    impl<T> HasMap for Box<T>
    where
        T: ?Sized,
    {
        type Input = T;
        type Map = BoxMap;
    }
};

/// A type level mapping that wraps a type in a [`Rc`](::alloc::rc::Rc).
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct RcMap;

#[cfg(feature = "alloc")]
const _: () = {
    use alloc::rc::Rc;

    impl<T> Map<T> for RcMap
    where
        T: ?Sized,
    {
        type Output = Rc<T>;
    }

    impl<T> InvMap<Rc<T>> for RcMap
    where
        T: ?Sized,
    {
        type Input = T;
    }

    impl<T> HasMap for Rc<T>
    where
        T: ?Sized,
    {
        type Input = T;
        type Map = RcMap;
    }
};

/// A type level mapping that wraps a type in a [`Arc`](::alloc::sync::Arc).
#[cfg(all(feature = "alloc", target_has_atomic = "ptr"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ArcMap;

#[cfg(all(feature = "alloc", target_has_atomic = "ptr"))]
const _: () = {
    use alloc::sync::Arc;

    impl<T> Map<T> for ArcMap
    where
        T: ?Sized,
    {
        type Output = Arc<T>;
    }

    impl<T> InvMap<Arc<T>> for ArcMap
    where
        T: ?Sized,
    {
        type Input = T;
    }

    impl<T> HasMap for Arc<T>
    where
        T: ?Sized,
    {
        type Input = T;
        type Map = ArcMap;
    }
};

/// A type level mapping that wraps a type in a [`Vec`](::alloc::vec::Vec).
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct VecMap;

#[cfg(feature = "alloc")]
const _: () = {
    use alloc::vec::Vec;

    impl<T> Map<T> for VecMap {
        type Output = Vec<T>;
    }

    impl<T> InvMap<Vec<T>> for VecMap {
        type Input = T;
    }

    impl<T> HasMap for Vec<T> {
        type Input = T;
        type Map = VecMap;
    }
};

/// A type level mapping that gets the [`ToOwned`](::alloc::borrow::ToOwned) output for a type.
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ToOwnedMap;

#[cfg(feature = "alloc")]
const _: () = {
    use alloc::{borrow::ToOwned, ffi::CString, string::String, vec::Vec};
    use core::ffi::CStr;

    impl<T> Map<T> for ToOwnedMap
    where
        T: ?Sized + ToOwned,
    {
        type Output = T::Owned;
    }

    impl<T> InvMap<Vec<T>> for ToOwnedMap
    where
        T: Clone,
    {
        type Input = [T];
    }

    impl InvMap<String> for ToOwnedMap {
        type Input = str;
    }

    impl InvMap<CString> for ToOwnedMap {
        type Input = CStr;
    }
};

#[cfg(feature = "std")]
const _: () = {
    use std::{
        ffi::{OsStr, OsString},
        path::{Path, PathBuf},
    };

    impl InvMap<OsString> for ToOwnedMap {
        type Input = OsStr;
    }

    impl InvMap<PathBuf> for ToOwnedMap {
        type Input = Path;
    }
};
