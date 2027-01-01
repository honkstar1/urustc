//! A `block` fragment is a function's body. It can follow a `where` clause
//! that ends in a comma, where a type would start another predicate.

trait Amount {
    fn amount(&self) -> usize;
}

impl Amount for &str {
    fn amount(&self) -> usize {
        self.len()
    }
}

impl Amount for u8 {
    fn amount(&self) -> usize {
        usize::from(*self)
    }
}

macro_rules! counters {
    (
        $counter:ident {
            fn $method:ident, $function:ident<$item:ident>(
                $total:ident, $($name:ident: $kind:ty),+ $(,)?
            ) $(-> $result:ty)? $body:block
        }
    ) => {
        trait $counter {
            fn $method(&mut self, $($name: $kind),+) $(-> $result)?
            where
                Self: Sized;
        }

        impl<$item: Amount> $counter for Vec<$item> {
            fn $method(&mut self, $($name: $kind),+) $(-> $result)?
            where
                Self: Sized,
            {
                let mut total = self.iter().map(|item| item.amount()).sum();
                $function::<$item>(&mut total, $($name),+)
            }
        }

        // The body comes right after the comma.
        fn $function<$item>($total: &mut usize, $($name: $kind),+) $(-> $result)?
        where
            $item: Amount,
        $body
    };
}

counters! {
    Counter {
        fn count, count_from<T>(total, extra: impl Amount, twice: bool) -> usize {
            *total += extra.amount() + size_of::<T>().min(2);
            *total * (1 + usize::from(twice))
        }
    }
}

// A `ty` fragment there is the next predicate's.
macro_rules! largest {
    ($name:ident, $kind:ty, $body:block) => {
        fn $name<T>(_: T) -> usize
        where
            T: Amount,
            $kind: Copy,
        $body
    };
}

largest!(none, u8, { 0 });
#[cfg(not_copied)]
largest!(wrong, String, { 1 });

fn main() {
    println!("{}", vec!["one", "three"].count(4u8, false));
    println!("{}", vec![1u8, 2].count("four", true));
    println!("{}", none("none"));
}
