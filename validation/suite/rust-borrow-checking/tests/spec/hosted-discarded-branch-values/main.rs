//! Nothing reads the value that a statement discards. So a branch may leave a
//! reference to one of its own temporaries there, which ends with the branch.
struct World {
    numbers: Vec<u8>,
}
struct Entity<'a> {
    world: &'a mut World,
    id: u8,
}

fn entity(world: &mut World, id: u8) -> Entity<'_> {
    Entity { world, id }
}
/// Changes the world, and returns the entity for another change.
fn insert<'e, 'a>(entity: &'e mut Entity<'a>, number: u8) -> &'e mut Entity<'a> {
    entity.world.numbers.push(10 * entity.id + number);
    entity
}
fn remove<'e, 'a>(entity: &'e mut Entity<'a>) -> &'e mut Entity<'a> {
    entity.world.numbers.pop();
    entity
}

fn apply(world: &mut World, commands: &[Option<u8>]) {
    for &command in commands {
        // Each arm has its own temporary, and the value of both is discarded.
        match command {
            Some(number) => insert(&mut entity(world, 1), number),
            None => remove(&mut entity(world, 2)),
        };
        // This also holds for the branches within a branch, and for a local.
        if let Some(number) = command {
            match number {
                5.. => insert(insert(&mut entity(world, 3), number), 9),
                _ => insert(&mut entity(world, 4), number),
            }
        } else {
            return;
        };
        if world.numbers.len() > 2 {
            let mut fifth = entity(world, 5);
            insert(&mut fifth, 0)
        } else {
            continue;
        };
    }
}

/// A variable is read later, so it keeps the temporary borrowed.
#[cfg(bound)]
fn bound(world: &mut World, more: bool) -> u8 {
    let last = match more {
        true => insert(&mut entity(world, 1), 1),
        false => remove(&mut entity(world, 2)),
    };
    last.id
}
/// So does `_`: this is no discarded value but an initializer.
#[cfg(wildcard)]
fn wildcard(world: &mut World, more: bool) {
    let _ = match more {
        true => insert(&mut entity(world, 1), 1),
        false => remove(&mut entity(world, 2)),
    };
}
/// A field of the value is read, although the statement discards the field.
#[cfg(field)]
fn field(world: &mut World, more: bool) {
    match more {
        true => insert(&mut entity(world, 1), 1),
        false => remove(&mut entity(world, 2)),
    }
    .id;
}

fn main() {
    let mut world = World { numbers: vec![] };
    apply(&mut world, &[Some(1), Some(5), None]);
    println!("{:?}", world.numbers);
}
