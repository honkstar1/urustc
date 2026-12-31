//! `type View<'a>: Reads<Self::Id, Item = Self::Item>` is a `Reads<u32>` where a
//! caller knows that `Id` is `u32`. So reading the view at a `u32` gives the
//! store's `Item`.

trait Reads<I> {
    type Item;
    fn read(&self, id: I) -> Option<Self::Item>;
}

trait Store {
    type Id;
    type Item;
    type View<'a>: Reads<Self::Id, Item = Self::Item>
    where
        Self: 'a;
    fn view(&self) -> Self::View<'_>;
}

trait Shop {
    type Goods: Store<Id = u32>;
    fn goods(&self) -> &Self::Goods;
}

type Item<S> = <<S as Shop>::Goods as Store>::Item;

fn item<S: Shop>(shop: &S, id: u32) -> Option<Item<S>> {
    shop.goods().view().read(id)
}

fn next<S: Shop>(shop: &S, id: u32) -> Result<(u32, Item<S>), u32> {
    let view = shop.goods().view();
    let item = match view.read(id + 1) {
        Some(item) => item,
        None => view.read(0).ok_or(id)?,
    };
    Ok((id + 1, item))
}

#[cfg(other_id)]
fn item_at<S: Shop>(shop: &S, id: u16) -> Option<Item<S>> {
    shop.goods().view().read(id)
}

#[cfg(other_item)]
fn item_id<S: Shop>(shop: &S, id: u32) -> Option<u32> {
    shop.goods().view().read(id)
}

struct Shelf(Vec<&'static str>);

struct Lines<'a>(&'a [&'static str]);

impl Reads<u32> for Lines<'_> {
    type Item = (usize, &'static str);

    fn read(&self, id: u32) -> Option<(usize, &'static str)> {
        let line = self.0.get(id as usize)?;
        Some((line.len(), line))
    }
}

impl Store for Shelf {
    type Id = u32;
    type Item = (usize, &'static str);
    type View<'a> = Lines<'a>;

    fn view(&self) -> Lines<'_> {
        Lines(&self.0)
    }
}

struct Corner {
    shelf: Shelf,
}

impl Shop for Corner {
    type Goods = Shelf;

    fn goods(&self) -> &Shelf {
        &self.shelf
    }
}

fn main() {
    let corner = Corner {
        shelf: Shelf(vec!["tea", "bread"]),
    };
    println!("{:?} {:?}", item(&corner, 1), item(&corner, 2));
    println!("{:?} {:?}", next(&corner, 0), next(&corner, 1));
    let empty = Corner {
        shelf: Shelf(vec![]),
    };
    println!("{:?}", next(&empty, 7));
}
