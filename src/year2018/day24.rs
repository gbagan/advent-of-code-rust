use ahash::{HashMap, HashMapExt};
use crate::util::parser::*;
use std::sync::Mutex;
use std::thread;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { ImmuneSystem, Infection }

type Attack = (usize, usize, Kind);

#[derive(Clone)]
struct Group {
    units: i32,
    hit_points: i32,
    immunity: u32,
    weakness: u32,
    damage: i32,
    attack_mask: u32,
    initiative: i32,
    chosen: bool
}

impl Group {
    fn effective_power(&self) -> i32 {
        self.damage * self.units
    }

    fn attack_damage(&self, defender: &Self) -> i32 {
        if self.attack_mask & defender.immunity != 0 {
            0
        } else if self.attack_mask & defender.weakness != 0 {
            2 * self.effective_power()
        } else {
            self.effective_power()
        }
    }

    fn attack(&self, defender: &mut Self) -> bool {
        let damage = self.attack_damage(defender) / defender.hit_points;
        let changed = damage > 0;
        defender.units -= damage;
        defender.chosen = false;
        changed
    }
}

fn parse_line<'a>(line: &'a str, dict: &mut HashMap<&'a str, u32>) -> Group {    
    let mut words = line.split_ascii_whitespace();
    let count = words.next().unwrap().to_unsigned::<i32>();
    words.next();
    words.next();
    words.next();
    let hit_points = words.next().unwrap().to_unsigned::<i32>();
    words.next();
    words.next();
    let mut read_immune = false;
    let mut immunity = 0;
    let mut weakness = 0;
    loop {
        let token = words.next().unwrap().trim_matches(['(', ')', ',', ';']);
        match token {
            "with" => break,
            "immune" => { read_immune = true; words.next(); }
            "weak" => { read_immune = false; words.next(); }
            _ => {
                let val = 1 << dict.len();
                let mask = *dict.entry(token).or_insert(val);
                if read_immune {
                    immunity |= mask;
                } else {
                    weakness |= mask;
                }
            }
        }
    }
    for _ in 0..4 {
        words.next();
    }
    let attack = words.next().unwrap().to_unsigned::<i32>();
    let val = 1 << dict.len();
    let attack_mask = *dict.entry(words.next().unwrap()).or_insert(val);
    for _ in 0..3 {
        words.next();
    }
    let initiative = words.next().unwrap().to_unsigned::<i32>();

    Group { units: count, hit_points, immunity, weakness, damage: attack, attack_mask, initiative, chosen: false }    
}

fn parse(input: &str) -> [Vec<Group>; 2] {
    let mut lines = input.lines().skip(1);
    let mut immune_system = Vec::with_capacity(10);
    let mut infection = Vec::with_capacity(10);
    let mut dict = HashMap::with_capacity(20);

    while let Some(line) = lines.next() && !line.is_empty() {
        immune_system.push(parse_line(line, &mut dict));
    }

    lines.next();

    for line in lines {
        infection.push(parse_line(line, &mut dict));
    }

    [immune_system, infection]
}


fn target_selection(attackers: &[Group], defenders: &mut [Group], kind: Kind, attacks: &mut [Option<Attack>]) {
    for (from, attacker) in attackers.iter().enumerate() {
        let target = (0..defenders.len())
            .filter(|&to| !defenders[to].chosen && attacker.attack_damage(&defenders[to]) > 0)
            .max_by_key(|&to| (
                attacker.attack_damage(&defenders[to]),
                defenders[to].effective_power(),
                defenders[to].initiative,
            ));
        if let Some(to) = target {
            defenders[to].chosen = true;
            attacks[(attacker.initiative-1) as usize] = Some((from, to, kind));
        } 
    }
}

fn simulate(immune_system: &[Group], infection: &[Group], boost: i32) -> Option<(Kind, i32)> {
    let mut immune_system = immune_system.to_vec();
    let mut infection = infection.to_vec();

    for group in &mut immune_system {
        group.damage += boost;
    }

    let mut attacks: Vec<Option<Attack>> = vec![None; immune_system.len() + infection.len()];
    
    loop {
        immune_system.sort_unstable_by_key(|u| (-u.effective_power(), -u.initiative));
        infection.sort_unstable_by_key(|u| (-u.effective_power(), -u.initiative));
        target_selection(&mut immune_system, &mut infection,  Kind::ImmuneSystem, &mut attacks);
        target_selection(&mut infection, &mut immune_system, Kind::Infection, &mut attacks);
        
        let mut changed = false;
        
        for attack in attacks.iter_mut().rev() {
            if let Some((from, to, kind)) = *attack {
                if kind == Kind::ImmuneSystem {
                    changed |= immune_system[from].attack(&mut infection[to]);
                } else {
                    changed |= infection[from].attack(&mut immune_system[to]);
                }
                *attack = None;
            }
        }

        if !changed {
            return None;
        }

        immune_system.retain(|group| group.units > 0);
        if immune_system.is_empty() {
            let remaining = infection.iter().map(|group| group.units).sum();
            return Some((Kind::Infection, remaining));
        }

        infection.retain(|group| group.units > 0);
        if infection.is_empty() {
            let remaining = immune_system.iter().map(|group| group.units).sum();
            return Some((Kind::ImmuneSystem, remaining));
        }
    }
}

pub struct Atomics {
    done: AtomicBool,
    counter: AtomicI32,
}

fn worker(immune_system: &[Group], infection: &[Group], shared: &Atomics, mutex: &Mutex<(i32, i32)>) {
    while !shared.done.load(Ordering::Relaxed) {
        let boost = shared.counter.fetch_add(1, Ordering::Relaxed);
        let res = simulate(immune_system, infection, boost);
        if let Some((Kind::ImmuneSystem, remaining)) = res {
            shared.done.store(true, Ordering::Relaxed);
            let mut m = mutex.lock().unwrap();
            if boost < m.0 {
                *m = (boost, remaining);
            }
        }
    }
}

pub fn solve(input: &str) -> (i32, i32) {
    let [immune_system, infection] = parse(input);
    let Some((_, p1)) = simulate(&immune_system, &infection, 0) else { panic!("No solution found")};
    
    let shared = Atomics {
        done: AtomicBool::new(false),
        counter: AtomicI32::new(1),
    };
    
    let mutex = Mutex::new((i32::MAX, 0));

    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().unwrap().get() {
            scope.spawn(|| worker(&immune_system, &infection, &shared, &mutex));
        }
    });

    let p2 = mutex.into_inner().unwrap().1;

    (p1, p2)
}