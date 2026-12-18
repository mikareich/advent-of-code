// Waypoints := {r, o, y, g, b, v}
//
// C: Waypoints -> C[Waypoints] is bijective,
// C(r) := 0, C(o) := 1, C(y) := 2, C(g) := 3, C(b) := 4, C(v) := 5
//
// +mod: C[Waypoints] x NN -> C[Waypoints], (a, b) |-> a + b mod |Waypoints|
// -mod: C[Waypoints] x NN -> C[Waypoints],
// 		(c, b) |-> c + (|Waypoints| - b mod |Waypoints|) mod |Waypoints|
//
// C(c) = C(a) +mod b <=> C(a) - 1 = C(c) -mod b;
//
// Examples:
// 	From r to b:
// 	d	= C(b) -mod C(r)
// 		= C(b) + (|Waypoints| - C(r) mod |Waypoints|) mod |Waypoints|
// 		= 4 + (6 mod |Waypoints|) mod |Waypoints|
// 		= 4 mod |Waypoints| = 4
//
// 	From b to r:
// 	d 	= C(r) -mod C(b) = 2
//
// 	From r to r:
// 	d 	= C(r) -mod C(r) = 0 = 6 mod |Waypoints|
//

use utils::{day::Day::Day2, read_input::read_input};

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

const WAYPOINTS: u8 = 6;

fn weight(waypoint: Waypoint) -> u8 {
    ((waypoint as u8) as i8 - 1).rem_euclid(WAYPOINTS as i8) as u8
}

fn route() -> Option<impl Iterator<Item = Waypoint>> {
    let mut route: Vec<Waypoint> = vec![];

    for byte in read_input(Day2)? {
        route.push(match byte {
            b'r' => Waypoint::Red,
            b'o' => Waypoint::Orange,
            b'y' => Waypoint::Yellow,
            b'g' => Waypoint::Green,
            b'b' => Waypoint::Blue,
            b'v' => Waypoint::Violet,
            b'\n' => break,
            _ => return None,
        });
    }

    route.sort_by(|a, b| weight(*b).cmp(&weight(*a)));
    Some(route.into_iter())
}

fn main() {
    let Some(mut route) = route() else {
        return;
    };

    let mut total_distance: usize = 0;
    let mut last_waypoint: u8 = 0;

    for waypoint in route {
        let inverse = (WAYPOINTS - (last_waypoint as u8)) % WAYPOINTS;
        let distance = match (waypoint as u8 + inverse) % WAYPOINTS {
            0 => WAYPOINTS,
            distance => distance,
        };

        total_distance += distance as usize;
        last_waypoint = waypoint as u8;
    }

    println!("{total_distance}");
}
