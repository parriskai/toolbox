use std::{marker::PhantomData, mem::MaybeUninit, ops::{Index, IndexMut}};

pub struct UnorderedVec<const CAP: usize, T: Unpin>{
    buffer: [MaybeUninit<T>; CAP],
    len: usize
} impl<const CAP: usize, T: Unpin> UnorderedVec<CAP, T>{
    pub fn new() -> UnorderedVec<CAP, T>{
        UnorderedVec{
            buffer: [const {MaybeUninit::uninit()}; CAP],
            len: 0
        }
    }

    pub fn len(&self) -> usize{self.len}

    pub fn is_empty(&self) -> bool {self.len == 0}

    pub fn is_full(&self) -> bool {self.len == CAP}

    pub unsafe fn unchecked_push(&mut self, t: T){
        *unsafe {self.buffer.get_unchecked_mut(self.len)} = MaybeUninit::new(t);

        self.len += 1;
    }

    pub fn push(&mut self, t: T){
        debug_assert!(!self.is_full(), "UnorderedVec is full!");

        // Saftey: We just checked
        unsafe {self.unchecked_push(t);}
    }

    pub fn try_push(&mut self, t: T) -> Result<(), T>{
        if self.is_full() {Err(t)}
        else {
            unsafe {self.unchecked_push(t);}
            Ok(())
        }
    }

    pub unsafe fn unchecked_pop(&mut self) -> T{
        self.len -= 1;

        // Saftey: Our upheld invariant is for all indices of self.buffer < self.len the contained value has been init'd
        // This value was (up until the above decrement) < self.len, aliasing axioms hold this is still true
        // Also we enforce T: Unpin so its fineeeee and definitly not a potental UAF surface...
        unsafe {self.buffer.get_unchecked(self.len).assume_init_read()}
    }

    pub fn pop(&mut self) -> T{
        debug_assert!(!self.is_empty(), "UnorderedVec is empty!");

        unsafe {self.unchecked_pop()}
    }

    pub fn try_pop(&mut self) -> Result<T, ()>{
        if self.is_empty() {Err(())}
        else {Ok(unsafe {self.unchecked_pop()})}
    }

    pub unsafe fn unchecked_remove(&mut self, index: usize) -> T {
        self.len -= 1;

        // See UnorderedVec::unchecked_pop() for saftey details
        let value = unsafe{self.buffer.get_unchecked(index).assume_init_read()};

        // Isnt tail so move tail to index
        if index != self.len {
            unsafe{
                std::ptr::copy_nonoverlapping(
                    self.buffer.get_unchecked(self.len),
                    self.buffer.get_unchecked_mut(index),
                    1
                );
            }
        }

        return value
    }

    pub fn remove(&mut self, index: usize) -> T {
        debug_assert!(index < self.len, "Index outside bounds!");

        unsafe {self.unchecked_remove(index)}
    }

    pub fn try_remove(&mut self, index: usize) -> Result<T, ()> {
        if index >= self.len{Err(())}
        else {Ok(unsafe {self.unchecked_remove(index)})}
    }

    pub unsafe fn get_unchecked(&self, index: usize) -> &T{
        unsafe {self.buffer.get_unchecked(index).assume_init_ref()}
    }

    pub fn get(&self, index: usize) -> Option<&T>{
        if index >= self.len{None}
        else {Some(unsafe {self.get_unchecked(index)})}
    }

    pub unsafe fn get_unchecked_mut(&mut self, index: usize) -> &mut T{
        unsafe {self.buffer.get_unchecked_mut(index).assume_init_mut()}
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T>{
        if index >= self.len{None}
        else {Some(unsafe {self.get_unchecked_mut(index)})}
    }

    pub fn retain<F>(&mut self, mut predicate: F) where F: FnMut(&mut T) -> bool{
        let mut index = 0;

        while index < self.len {
            let should_keep = predicate(
                unsafe {
                    self.buffer[index].assume_init_mut()
                }
            );

            // If we plan on keeping it move on
            if should_keep {
                index += 1;
            } else {
                // Otherwise remove the element
                self.len -= 1;
                unsafe {
                    self.buffer[index].assume_init_drop();
                    
                    // And write over it with the tail
                    if index != self.len {
                        std::ptr::copy_nonoverlapping(
                            &self.buffer[self.len],
                            &mut self.buffer[index],
                            1,
                        );
                    }
                }
                // Dont advance, if we weren't at the last index the tail got coppied here and now goes next
            }
        }
    }
} impl<const CAP: usize, T: Unpin> Drop for UnorderedVec<CAP, T>{
    fn drop(&mut self) {
        if self.is_empty(){return;}

        for item in &mut self.buffer[0..self.len]{
            unsafe {item.assume_init_drop();}
        }
    }
} impl<const CAP: usize, T: Unpin> Index<usize> for UnorderedVec<CAP, T>{
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < self.len, "Index out of bounds!");

        unsafe {self.get_unchecked(index)}
    }
} impl<const CAP:usize, T: Unpin> IndexMut<usize> for UnorderedVec<CAP, T>{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < self.len, "Index out of bounds!");

        unsafe {self.get_unchecked_mut(index)}
    }
} impl<const CAP: usize, T: Unpin> IntoIterator for UnorderedVec<CAP, T>{
    type IntoIter = IntoIter<CAP, T>;
    type Item = T;

    fn into_iter(self) -> Self::IntoIter {
        let this = std::mem::ManuallyDrop::new(self);

        unsafe {
            IntoIter {
                buffer: std::ptr::read(&this.buffer),
                index: 0,
                len: this.len,
            }
        }
    }
}

impl<'inner, const CAP: usize, T: Unpin> IntoIterator for &'inner UnorderedVec<CAP, T>{
    type IntoIter = Iter<'inner, CAP, T>;
    type Item = &'inner T;

    fn into_iter(self) -> Self::IntoIter {
        Iter{
            index: 0,
            inner: self
        }
    }
} impl<'inner, const CAP: usize, T: Unpin> IntoIterator for &'inner mut UnorderedVec<CAP, T>{
    type IntoIter = IterMut<'inner, CAP, T>;
    type Item = &'inner mut T;

    fn into_iter(self) -> Self::IntoIter {
        IterMut {
            ptr: self.buffer.as_mut_ptr().cast(),
            remaining: self.len,
            _marker: PhantomData,
        }
    }
}

pub struct Iter<'inner, const CAP: usize, T: Unpin>{
    index: usize,
    inner: &'inner UnorderedVec<CAP, T>
} impl<'inner, const CAP: usize, T: Unpin> Iterator for Iter<'inner, CAP, T>{
    type Item = &'inner T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.inner.len{
            let value = unsafe {self.inner.get_unchecked(self.index)};
            self.index += 1;
            Some(value)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
} impl<'inner, const CAP: usize, T: Unpin> ExactSizeIterator for Iter<'inner, CAP, T>{
    fn len(&self) -> usize {
        self.inner.len - self.index
    }
}

pub struct IterMut<'inner, const CAP: usize, T: Unpin>{
    ptr: *mut T,
    remaining: usize,
    _marker: PhantomData<&'inner mut T>,
} impl<'inner, const CAP: usize, T: Unpin> Iterator for IterMut<'inner, CAP, T>{
    type Item = &'inner mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }

        unsafe {
            let value = &mut *self.ptr;
            self.ptr = self.ptr.add(1);
            self.remaining -= 1;
            Some(value)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
} impl<'inner, const CAP: usize, T: Unpin> ExactSizeIterator for IterMut<'inner, CAP, T>{
    fn len(&self) -> usize {
        self.remaining
    }
}

pub struct IntoIter<const CAP: usize, T> {
    buffer: [MaybeUninit<T>; CAP],
    index: usize,
    len: usize,
} impl<const CAP: usize, T> Iterator for IntoIter<CAP, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.len {
            return None;
        }

        let value = unsafe {
            self.buffer[self.index].assume_init_read()
        };

        self.index += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.len - self.index;
        (remaining, Some(remaining))
    }
} impl<const CAP: usize, T> Drop for IntoIter<CAP, T> {
    fn drop(&mut self) {
        for i in self.index..self.len {
            unsafe {
                self.buffer[i].assume_init_drop();
            }
        }
    }
} impl<const CAP: usize, T> ExactSizeIterator for IntoIter<CAP, T> {}