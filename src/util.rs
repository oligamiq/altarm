use std::borrow::Borrow;

pub trait ContainsAndIter<'a, B: PartialEq + 'a>: IntoIterator<Item = &'a Self::N> + Copy
where
{
    type N: Borrow<B> + 'a;

    fn contains(self, item: impl Borrow<B>) -> bool
    {
        <Self as IntoIterator>::into_iter(self).any(|c| c.borrow() == item.borrow())
    }

    fn iter(self) -> impl Iterator<Item = &'a B>
    {
        <Self as IntoIterator>::into_iter(self).map(Borrow::borrow)
    }
}

impl<'a, B: PartialEq + 'a, T: Borrow<B> + 'a, I: IntoIterator<Item = &'a T> + Copy> ContainsAndIter<'a, B> for I
{
    type N = T;
}
