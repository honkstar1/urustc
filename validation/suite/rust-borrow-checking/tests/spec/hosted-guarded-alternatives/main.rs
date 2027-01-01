//! `Active(s) | Closing(s) if ..` borrows `s` for the alternative that
//! matches. If the guard fails, the later alternatives and arms test only what
//! the earlier tests left open, so the borrow may be the function's result.

enum Session {
    Idle,
    Active(Connection),
    Closing(Connection),
}

struct Connection {
    id: u8,
    sent: u32,
}

/// Both alternatives share the test of the variant.
fn find(session: &mut Session, id: u8) -> Option<&mut Connection> {
    match session {
        Session::Active(found) | Session::Closing(found) if found.id == id => Some(found),
        _ => None,
    }
}

struct Ports {
    first: Option<u8>,
    second: Option<u8>,
}

/// The second alternative tests another field than the first one borrows.
fn high_port(ports: &mut Ports) -> Option<&mut u8> {
    match ports {
        Ports {
            first: Some(port), ..
        }
        | Ports {
            second: Some(port), ..
        } if *port > 9 => Some(port),
        _ => None,
    }
}

/// One test tells 1, 2 and the other values apart. Once the guard has failed,
/// the second arm reads nothing again.
fn change(port: &mut Option<u8>, change: bool) -> Option<&mut u8> {
    match port {
        Some(port @ 1) if change => Some(port),
        Some(2) => None,
        _ => None,
    }
}

/// Each range is a test of its own, so the second arm reads the borrowed port.
#[cfg(new_test)]
fn change_range(port: &mut Option<u8>, change: bool) -> Option<&mut u8> {
    match port {
        Some(port @ 1..=5) if change => Some(port),
        Some(6..=9) => None,
        _ => None,
    }
}

/// The first alternative's borrow lives on in `all` when the loop comes back.
#[cfg(loops)]
fn collect<'a>(session: &'a mut Session, all: &mut Vec<&'a mut Connection>) {
    for id in 0..2 {
        match session {
            Session::Active(found) | Session::Closing(found) if found.id == id => all.push(found),
            _ => {}
        }
    }
}

/// The second alternative tests what the first one has borrowed.
#[cfg(borrowed)]
fn either(pair: &mut (u8, u8)) -> Option<&mut u8> {
    match pair {
        (found, 1) | (2, found) if *found == 3 => Some(found),
        _ => None,
    }
}

fn main() {
    let mut sessions = [
        Session::Idle,
        Session::Active(Connection { id: 1, sent: 0 }),
        Session::Closing(Connection { id: 2, sent: 5 }),
    ];
    for session in &mut sessions {
        for id in 1..3 {
            if let Some(found) = find(session, id) {
                found.sent += u32::from(id);
                println!("{} {}", found.id, found.sent);
            }
        }
    }
    let mut ports = Ports {
        first: Some(8),
        second: Some(80),
    };
    if let Some(port) = high_port(&mut ports) {
        *port += 1;
    }
    println!("{:?} {:?}", ports.first, ports.second);
    let mut ports = [Some(1), Some(2), Some(3)];
    for port in &mut ports {
        if let Some(port) = change(port, true) {
            *port = 7;
        }
    }
    println!("{ports:?}");
}
