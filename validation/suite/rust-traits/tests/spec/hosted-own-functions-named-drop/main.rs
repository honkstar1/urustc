//! `Drop::drop` cannot be called, but a type may have a function `drop` of its
//! own. A path finds that one first, as it finds any function of the type.
struct Slot {
    name: &'static str,
    uses: u32,
}

impl Drop for Slot {
    fn drop(&mut self) {
        println!("destructor of {}", self.name);
        Slot::drop(self, 1);
        Self::drop(self, 2);
    }
}

impl Slot {
    /// Not the destructor: it has another signature, and may be called.
    fn drop(slot: &mut Slot, uses: u32) {
        slot.uses += uses;
        println!("{} has {} uses", slot.name, slot.uses);
    }
}

/// Here it takes the value itself, whose destructor runs at its end.
struct Ticket(u32);

impl Drop for Ticket {
    fn drop(&mut self) {
        println!("destructor of ticket {}", self.0);
    }
}

impl Ticket {
    fn drop(self) -> u32 {
        println!("ticket {} is returned", self.0);
        self.0
    }
}

#[cfg(destructor)]
fn twice(ticket: &mut Ticket) {
    <Ticket as Drop>::drop(ticket);
}

struct Plain;

impl Drop for Plain {
    fn drop(&mut self) {
        println!("destructor of plain");
    }
}

#[cfg(only_destructor)]
fn early(mut plain: Plain) {
    Plain::drop(&mut plain);
}

fn main() {
    let mut slot = Slot {
        name: "first",
        uses: 0,
    };
    Slot::drop(&mut slot, 10);
    let _plain = Plain;
    let sum = Ticket::drop(Ticket(4)) + Ticket(5).drop();
    println!("{sum}");
    let function: fn(Ticket) -> u32 = Ticket::drop;
    println!("{}", function(Ticket(6)));
}
