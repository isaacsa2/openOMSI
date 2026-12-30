//! The company a dedicated server runs (`company = 1` in `server.cfg`): its bank account and
//! debt, its fleet with wear, dirt and age, and what the players who drive its buses earn it.
//! Kept in `company.json` beside `server.cfg`; the server's loop is the only one to change it
//! (an admin's `Order` reaches it through the administration's queue).
//!
//! A company day is a day the server ran: days it was off cost nothing. A bus ages a month
//! each company day, so that a fleet grows old within weeks of play. Money is in whole units
//! of whatever the server calls it.
//!
//! Passengers and positions are what the players' games report: good enough for a company
//! that is one for everybody on the server, no proof of anything.

use super::{NAME_MAX, clean, game_path, id, short_text};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const SCHEMA: u32 = 1;
const FLEET_MAX: usize = 200;
const DRIVERS_MAX: usize = 500;
const LEDGER_MAX: usize = 300;
const DAYS_MAX: usize = 60;
/// An amount an admin may type at most.
const AMOUNT_MAX: i64 = 10_000_000;

const START_BALANCE: i64 = 80_000;
const FARE: f64 = 3.0;
const WAGE_KM: f64 = 0.8;
/// What the town pays for each kilometre driven on a tour of the timetable.
const TOUR_KM: f64 = 2.0;
const WASH: i64 = 30;
const REPAIR_POINT: f64 = 22.0;
/// Below this condition a bus stays in the depot.
const UNFIT: f64 = 25.0;
const WEAR_KM: f64 = 0.05;
const DIRT_KM: f64 = 0.25;
const DIRT_PASSENGER: f64 = 0.04;
/// What a month of age leaves of a bus's price.
const MONTH_VALUE: f64 = 0.985;
const UPKEEP: f64 = 15.0;
const UPKEEP_MONTH: f64 = 0.25;
const LOAN_DAY: f64 = 0.002;
const CREDIT: i64 = 20_000;
/// Days in the red after which the bank lends no more.
const RED_DAYS: u32 = 7;

/// Faster than this between two looks is a teleport, not a drive (m/s).
const FASTEST: f64 = 45.0;
const ABOARD_MAX: u32 = 250;
const BOOK_EVERY: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Midi,
    #[default]
    Solo,
    Articulated,
}

impl Size {
    fn price(self) -> i64 {
        match self {
            Size::Midi => 45_000,
            Size::Solo => 60_000,
            Size::Articulated => 90_000,
        }
    }

    fn energy_km(self) -> f64 {
        match self {
            Size::Midi => 0.35,
            Size::Solo => 0.45,
            Size::Articulated => 0.65,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bus {
    pub id: String,
    /// The bus file (`Vehicles/MAN_SD200/MAN_SD77.bus`): who drives it drives this bus.
    pub bus: String,
    pub number: String,
    pub size: Size,
    /// The player it is kept for; empty: whoever takes it.
    pub driver: String,
    pub km: f64,
    /// 0 to 100, as `clean`.
    pub condition: f64,
    pub clean: f64,
    pub age_months: u32,
    /// What it earned less what it cost, its purchase left out.
    pub earned: i64,
}

impl Bus {
    fn price_at(size: Size, months: u32) -> i64 {
        let left = MONTH_VALUE.powf(f64::from(months)).max(0.05);
        (size.price() as f64 * left).round() as i64
    }

    pub fn value(&self) -> i64 {
        let kept = 0.4 + 0.6 * self.condition / 100.0;
        (Bus::price_at(self.size, self.age_months) as f64 * kept).round() as i64
    }

    /// The best condition a workshop can give it back: an old bus is never new again.
    pub fn best_condition(&self) -> f64 {
        (100.0 - f64::from(self.age_months) * 0.25).max(60.0)
    }

    pub fn fit(&self) -> bool {
        self.condition >= UNFIT
    }

    pub fn repair_cost(&self) -> i64 {
        ((self.best_condition() - self.condition).max(0.0) * REPAIR_POINT).ceil() as i64
    }

    pub fn upkeep(&self) -> i64 {
        (UPKEEP + UPKEEP_MONTH * f64::from(self.age_months)).round() as i64
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Driver {
    pub shifts: u32,
    pub km: f64,
    pub passengers: u64,
    pub earned: i64,
}

/// One movement of the account.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// Seconds since 1970.
    pub at: u64,
    pub kind: String,
    pub text: String,
    pub amount: i64,
    pub balance: i64,
}

/// A company day: what came in (above zero) and went out (below), by kind.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    /// Days since 1970.
    pub day: i64,
    pub km: f64,
    pub passengers: u64,
    pub lines: BTreeMap<String, i64>,
}

impl Day {
    /// The day's profit or loss. (A bus bought is still the company's and a loan has to be
    /// given back: neither is one.)
    pub fn net(&self) -> i64 {
        self.lines
            .iter()
            .filter(|(k, _)| !matches!(k.as_str(), "bus" | "sale" | "loan" | "repayment"))
            .map(|(_, v)| *v)
            .sum()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Business {
    pub schema: u32,
    pub name: String,
    pub balance: i64,
    pub loan: i64,
    /// What a passenger pays, and a driver earns by the kilometre.
    pub fare: f64,
    pub wage_km: f64,
    /// Company days in a row that ended below zero.
    pub red_days: u32,
    pub buses: Vec<Bus>,
    pub drivers: BTreeMap<String, Driver>,
    /// The newest last, as `days`.
    pub ledger: VecDeque<Entry>,
    pub today: Day,
    pub days: VecDeque<Day>,
}

impl Default for Business {
    fn default() -> Self {
        Business {
            schema: SCHEMA,
            name: String::new(),
            balance: START_BALANCE,
            loan: 0,
            fare: FARE,
            wage_km: WAGE_KM,
            red_days: 0,
            buses: Vec::new(),
            drivers: BTreeMap::new(),
            ledger: VecDeque::new(),
            today: Day::default(),
            days: VecDeque::new(),
        }
    }
}

/// What an admin asks of the company (`{"op": "company", "action": "buy", ...}`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Order {
    Rename {
        name: String,
    },
    Rates {
        fare: f64,
        wage_km: f64,
    },
    /// A bus from the market, `months` old (0: new).
    Buy {
        bus: String,
        #[serde(default)]
        number: String,
        #[serde(default)]
        size: Size,
        #[serde(default)]
        months: u32,
    },
    Sell {
        id: String,
    },
    Wash {
        id: String,
    },
    Repair {
        id: String,
    },
    /// Keep a bus for one player (empty: for whoever takes it).
    Assign {
        id: String,
        #[serde(default)]
        driver: String,
    },
    Borrow {
        amount: i64,
    },
    Repay {
        amount: i64,
    },
}

impl Order {
    /// The day's work of a dispatcher; everything else moves the company's money or terms.
    pub fn is_dispatch(&self) -> bool {
        matches!(self, Order::Wash { .. } | Order::Assign { .. })
    }

    /// One line for the records.
    pub fn summary(&self) -> String {
        match self {
            Order::Rename { name } => format!("company: name {name}"),
            Order::Rates { fare, wage_km } => {
                format!("company: fare {fare}, wage {wage_km} a km")
            }
            Order::Buy {
                bus,
                number,
                months,
                ..
            } => format!("company: buy {bus} {number} ({months} months old)"),
            Order::Sell { id } => format!("company: sell bus {id}"),
            Order::Wash { id } => format!("company: wash bus {id}"),
            Order::Repair { id } => format!("company: repair bus {id}"),
            Order::Assign { id, driver } if driver.trim().is_empty() => {
                format!("company: bus {id} for whoever takes it")
            }
            Order::Assign { id, driver } => format!("company: bus {id} for {driver}"),
            Order::Borrow { amount } => format!("company: borrow {amount}"),
            Order::Repay { amount } => format!("company: repay {amount}"),
        }
    }
}

fn amount_ok(amount: i64) -> Result<()> {
    ensure!(
        (1..=AMOUNT_MAX).contains(&amount),
        "an amount from 1 to {AMOUNT_MAX}"
    );
    Ok(())
}

impl Business {
    pub fn fleet_value(&self) -> i64 {
        self.buses.iter().map(Bus::value).sum()
    }

    /// What the bank still lends.
    pub fn credit(&self) -> i64 {
        if self.red_days >= RED_DAYS {
            return 0;
        }
        (CREDIT + self.fleet_value() / 2 - self.loan).max(0)
    }

    fn bus_mut(&mut self, id: &str) -> Result<&mut Bus> {
        self.buses
            .iter_mut()
            .find(|b| b.id == id)
            .context("the company has no such bus")
    }

    fn note(&mut self, at: u64, kind: &str, text: String, amount: i64) {
        if self.ledger.len() >= LEDGER_MAX {
            self.ledger.pop_front();
        }
        self.ledger.push_back(Entry {
            at,
            kind: kind.into(),
            text,
            amount,
            balance: self.balance,
        });
    }

    fn count(&mut self, kind: &str, amount: i64) {
        self.balance += amount;
        *self.today.lines.entry(kind.into()).or_insert(0) += amount;
    }

    fn book(&mut self, at: u64, kind: &str, text: String, amount: i64) {
        self.count(kind, amount);
        self.note(at, kind, text, amount);
    }

    fn afford(&self, cost: i64) -> Result<()> {
        ensure!(
            cost <= self.balance,
            "it costs {cost} and the company has {}",
            self.balance
        );
        Ok(())
    }

    /// Do an order at `at` (seconds since 1970); what was done, for the records.
    pub fn apply(&mut self, order: &Order, at: u64) -> Result<String> {
        match order {
            Order::Rename { name } => {
                let name = short_text(name, NAME_MAX)?;
                ensure!(!name.is_empty(), "the name is empty");
                self.name = name;
                Ok(format!("the company is called {}", self.name))
            }
            Order::Rates { fare, wage_km } => {
                ensure!((0.0..=100.0).contains(fare), "a fare from 0 to 100");
                ensure!((0.0..=100.0).contains(wage_km), "a wage from 0 to 100 a km");
                self.fare = *fare;
                self.wage_km = *wage_km;
                Ok("the new rates count from now on".into())
            }
            Order::Buy {
                bus,
                number,
                size,
                months,
            } => self.buy(bus, number, *size, *months, at),
            Order::Sell { id } => {
                let i = self
                    .buses
                    .iter()
                    .position(|b| b.id == *id)
                    .context("the company has no such bus")?;
                let bus = self.buses.remove(i);
                let price = bus.value();
                self.book(at, "sale", bus_label(&bus), price);
                Ok(format!("sold {} for {price}", bus_label(&bus)))
            }
            Order::Wash { id } => {
                self.afford(WASH)?;
                let bus = self.bus_mut(id)?;
                ensure!(bus.clean < 99.5, "the bus is clean");
                bus.clean = 100.0;
                bus.earned -= WASH;
                let label = bus_label(bus);
                self.book(at, "wash", label.clone(), -WASH);
                Ok(format!("washed {label}"))
            }
            Order::Repair { id } => {
                let cost = self.bus_mut(id)?.repair_cost();
                ensure!(cost > 0, "there is nothing to repair");
                self.afford(cost)?;
                let bus = self.bus_mut(id)?;
                bus.condition = bus.best_condition();
                bus.earned -= cost;
                let label = bus_label(bus);
                self.book(at, "repair", label.clone(), -cost);
                Ok(format!("repaired {label} for {cost}"))
            }
            Order::Assign { id, driver } => {
                let driver = short_text(driver, 64)?;
                let bus = self.bus_mut(id)?;
                bus.driver = driver;
                Ok(if bus.driver.is_empty() {
                    format!("{} is for whoever takes it", bus_label(bus))
                } else {
                    format!("{} is kept for {}", bus_label(bus), bus.driver)
                })
            }
            Order::Borrow { amount } => {
                amount_ok(*amount)?;
                let credit = self.credit();
                ensure!(*amount <= credit, "the bank lends {credit} at most now");
                self.loan += amount;
                self.book(at, "loan", String::new(), *amount);
                Ok(format!("borrowed {amount}"))
            }
            Order::Repay { amount } => {
                amount_ok(*amount)?;
                let amount = (*amount).min(self.loan);
                ensure!(amount > 0, "the company owes the bank nothing");
                self.afford(amount)?;
                self.loan -= amount;
                self.book(at, "repayment", String::new(), -amount);
                Ok(format!("repaid {amount}, {} still owed", self.loan))
            }
        }
    }

    fn buy(
        &mut self,
        file: &str,
        number: &str,
        size: Size,
        months: u32,
        at: u64,
    ) -> Result<String> {
        ensure!(self.buses.len() < FLEET_MAX, "the fleet is full");
        let file = game_path(file);
        let lower = file.to_lowercase();
        ensure!(
            lower.starts_with("vehicles/") && (lower.ends_with(".bus") || lower.ends_with(".ovh")),
            "a bus file, as Vehicles/MAN_SD200/MAN_SD77.bus"
        );
        ensure!(months <= 240, "a bus is at most 240 months old");
        let number = short_text(number, 12)?;
        if !number.is_empty() && self.buses.iter().any(|b| same(&b.number, &number)) {
            bail!("another bus has the number {number}");
        }
        let price = Bus::price_at(size, months);
        self.afford(price)?;
        let mut bus = Bus {
            id: id::new(),
            bus: file,
            number,
            size,
            clean: 100.0,
            age_months: months,
            ..Default::default()
        };
        // (a used bus comes as it was driven, not as a workshop would hand it over)
        bus.condition = (100.0 - f64::from(months) * 0.35).max(40.0);
        let label = bus_label(&bus);
        self.buses.push(bus);
        self.book(at, "bus", label.clone(), -price);
        Ok(format!("bought {label} for {price}"))
    }

    /// The day `day` has come: the one before is closed - upkeep, interest, a month of age.
    fn turn_to(&mut self, day: i64, at: u64) {
        if day <= self.today.day {
            return;
        }
        if self.today.day != 0 {
            let upkeep: i64 = self.buses.iter().map(Bus::upkeep).sum();
            if upkeep > 0 {
                self.book(at, "upkeep", String::new(), -upkeep);
            }
            let interest = (self.loan as f64 * LOAN_DAY).ceil() as i64;
            if interest > 0 {
                self.book(at, "interest", String::new(), -interest);
            }
            for b in &mut self.buses {
                b.earned -= b.upkeep();
                b.age_months += 1;
                b.condition = b.condition.min(b.best_condition());
            }
            self.red_days = if self.balance < 0 {
                self.red_days + 1
            } else {
                0
            };
            if self.days.len() >= DAYS_MAX {
                self.days.pop_front();
            }
            self.days.push_back(std::mem::take(&mut self.today));
        }
        self.today.day = day;
    }
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn bus_label(b: &Bus) -> String {
    let file = b.bus.rsplit('/').next().unwrap_or(&b.bus);
    if b.number.is_empty() {
        file.to_string()
    } else {
        format!("{} ({file})", b.number)
    }
}

/// A player at the wheel, as the server sees them.
#[derive(Debug, Clone, Copy)]
pub struct Seen<'a> {
    /// The connection: a player who comes back is another one.
    pub conn: u64,
    pub player: &'a str,
    pub bus: &'a str,
    pub on_tour: bool,
    pub passengers: u32,
    pub x: f64,
    pub y: f64,
}

/// A player driving a bus of the company.
#[derive(Debug, Default)]
struct Shift {
    bus: String,
    player: String,
    x: f64,
    y: f64,
    aboard: u32,
    /// Money not booked yet, by kind: the account knows whole units only.
    open: BTreeMap<&'static str, f64>,
    net: i64,
}

/// The company at work: its state, its file, and who drives for it now.
#[derive(Debug)]
pub struct Office {
    business: Business,
    path: PathBuf,
    shifts: HashMap<u64, Shift>,
    /// The bus each player was told about, so that they are told once.
    told: HashMap<u64, String>,
    last: Option<Instant>,
    booked: Option<Instant>,
}

impl Office {
    /// The company of the file at `path`, a new one when it is not there. A file that cannot
    /// be read is an error: it is not written over.
    pub fn open(path: &Path) -> Result<Office> {
        let business = match std::fs::read(path) {
            Ok(bytes) => {
                let b: Business = serde_json::from_slice(&bytes)
                    .with_context(|| format!("reading {}", path.display()))?;
                ensure!(
                    b.schema <= SCHEMA,
                    "{} comes from a newer openOMSI",
                    path.display()
                );
                b
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Business::default(),
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        Ok(Office {
            business,
            path: path.into(),
            shifts: HashMap::new(),
            told: HashMap::new(),
            last: None,
            booked: None,
        })
    }

    pub fn business(&self) -> &Business {
        &self.business
    }

    /// Written aside first, so that a crash never leaves half a file.
    fn save(&self, b: &Business) -> Result<()> {
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(b)?)
            .with_context(|| format!("writing {}", tmp.display()))?;
        std::fs::rename(&tmp, &self.path)
            .with_context(|| format!("writing {}", self.path.display()))
    }

    /// Do an admin's order and keep it: one that cannot be written down is not done.
    pub fn order(&mut self, order: &Order, at: u64) -> Result<String> {
        if let Order::Sell { id } | Order::Wash { id } | Order::Repair { id } = order {
            if let Some(s) = self.shifts.values().find(|s| s.bus == *id) {
                bail!("{} is driving that bus now", s.player);
            }
        }
        let mut next = self.business.clone();
        let done = next.apply(order, at)?;
        self.save(&next)?;
        self.business = next;
        Ok(done)
    }

    /// About once a second: who drives which bus of the company, how far and with whom. What
    /// to tell which player (by connection).
    pub fn tick(&mut self, now: Instant, at: u64, seen: &[Seen]) -> Vec<(u64, String)> {
        let dt = self
            .last
            .replace(now)
            .map_or(0.0, |l| now.saturating_duration_since(l).as_secs_f64())
            .min(5.0);
        self.business.turn_to((at / 86_400) as i64, at);
        let mut say = Vec::new();

        let gone: Vec<u64> = self
            .shifts
            .iter()
            .filter(|(conn, s)| {
                let bus = self.business.buses.iter().find(|b| b.id == s.bus);
                bus.is_none_or(|b| {
                    !b.fit()
                        || !seen
                            .iter()
                            .any(|p| p.conn == **conn && same(&b.bus, &slashes(p.bus)))
                })
            })
            .map(|(conn, _)| *conn)
            .collect();
        for conn in gone {
            self.end_shift(conn, at);
        }
        self.told.retain(|c, _| seen.iter().any(|p| p.conn == *c));

        for p in seen {
            if self.shifts.contains_key(&p.conn) {
                self.drive(p, dt);
            } else if let Some(text) = self.start_shift(p) {
                say.push((p.conn, text));
            }
        }

        // (a server that is killed loses a minute of driving at most)
        let due = self
            .booked
            .is_none_or(|b| now.saturating_duration_since(b) >= BOOK_EVERY);
        if due {
            self.booked = Some(now);
            let conns: Vec<u64> = self.shifts.keys().copied().collect();
            for conn in conns {
                self.book_shift(conn);
            }
            if let Err(e) = self.save(&self.business) {
                log::warn!("company: {e:#}");
            }
        }
        say
    }

    /// A player at the wheel without a shift: one begins when their bus is one of the company.
    fn start_shift(&mut self, p: &Seen) -> Option<String> {
        let file = slashes(p.bus);
        let player = clean(p.player);
        let of_kind: Vec<&Bus> = self
            .business
            .buses
            .iter()
            .filter(|b| same(&b.bus, &file))
            .collect();
        if of_kind.is_empty() {
            return None;
        }
        let free: Vec<&Bus> = of_kind
            .into_iter()
            .filter(|b| b.fit() && !self.shifts.values().any(|s| s.bus == b.id))
            .collect();
        let bus = free
            .iter()
            .find(|b| !b.driver.is_empty() && same(&b.driver, &player))
            .or_else(|| free.iter().find(|b| b.driver.is_empty()))
            .map(|b| (b.id.clone(), bus_label(b)));
        let Some((id, label)) = bus else {
            // (once for this bus, not every second)
            if self.told.get(&p.conn) == Some(&file) {
                return None;
            }
            self.told.insert(p.conn, file);
            return Some(
                "No bus of this kind is free in the company's depot: this drive does not count."
                    .into(),
            );
        };
        self.told.remove(&p.conn);
        self.shifts.insert(
            p.conn,
            Shift {
                bus: id,
                player,
                x: p.x,
                y: p.y,
                aboard: p.passengers.min(ABOARD_MAX),
                ..Default::default()
            },
        );
        Some(format!("You drive {label} for the company."))
    }

    fn drive(&mut self, p: &Seen, dt: f64) {
        let b = &mut self.business;
        let Some(s) = self.shifts.get_mut(&p.conn) else {
            return;
        };
        let Some(bus) = b.buses.iter_mut().find(|x| x.id == s.bus) else {
            return;
        };
        let metres = (p.x - s.x).hypot(p.y - s.y);
        (s.x, s.y) = (p.x, p.y);
        // (put somewhere else, or a position that is no number: not driven)
        let km = if metres <= FASTEST * dt {
            metres / 1000.0
        } else {
            0.0
        };
        let aboard = p.passengers.min(ABOARD_MAX);
        let boarded = aboard.saturating_sub(s.aboard);
        s.aboard = aboard;

        let comfort = 0.7 + 0.3 * bus.clean / 100.0;
        let mut open = |kind: &'static str, amount: f64| {
            *s.open.entry(kind).or_insert(0.0) += amount;
        };
        open("fares", f64::from(boarded) * b.fare * comfort);
        if p.on_tour {
            open("contract", km * TOUR_KM);
        }
        open("energy", -km * bus.size.energy_km());
        open("wages", -km * b.wage_km);

        let years = f64::from(bus.age_months) / 12.0;
        bus.km += km;
        bus.condition = (bus.condition - km * WEAR_KM * (1.0 + 0.1 * years)).max(0.0);
        bus.clean = (bus.clean - km * DIRT_KM - f64::from(boarded) * DIRT_PASSENGER).max(0.0);
        b.today.km += km;
        b.today.passengers += u64::from(boarded);
        if let Some(d) = driver_of(&mut b.drivers, &s.player) {
            d.km += km;
            d.passengers += u64::from(boarded);
        }
    }

    /// The whole units a shift made so far, into the account.
    fn book_shift(&mut self, conn: u64) {
        let b = &mut self.business;
        let Some(s) = self.shifts.get_mut(&conn) else {
            return;
        };
        for (kind, amount) in &mut s.open {
            let whole = amount.trunc();
            *amount -= whole;
            let whole = whole as i64;
            if whole == 0 {
                continue;
            }
            b.count(kind, whole);
            s.net += whole;
            if let Some(bus) = b.buses.iter_mut().find(|x| x.id == s.bus) {
                bus.earned += whole;
            }
            if *kind == "wages" {
                if let Some(d) = driver_of(&mut b.drivers, &s.player) {
                    d.earned -= whole;
                }
            }
        }
    }

    fn end_shift(&mut self, conn: u64, at: u64) {
        self.book_shift(conn);
        let Some(s) = self.shifts.remove(&conn) else {
            return;
        };
        // (who only sat down in the bus fills no records)
        if s.net == 0 {
            return;
        }
        if let Some(d) = driver_of(&mut self.business.drivers, &s.player) {
            d.shifts += 1;
        }
        // (its money is in the account already: the entry says how much the shift made)
        self.business.note(at, "shift", s.player, s.net);
    }

    /// Every shift ends and the books are written: the server stops.
    pub fn close(&mut self, at: u64) {
        let conns: Vec<u64> = self.shifts.keys().copied().collect();
        for conn in conns {
            self.end_shift(conn, at);
        }
        if let Err(e) = self.save(&self.business) {
            log::warn!("company: {e:#}");
        }
    }

    /// The company as the panel shows it, with what follows from its state.
    pub fn view(&self) -> Value {
        let b = &self.business;
        let buses: Vec<Value> = b
            .buses
            .iter()
            .map(|x| {
                json!({
                    "id": x.id, "bus": x.bus, "number": x.number, "size": x.size,
                    "driver": x.driver, "km": x.km, "condition": x.condition,
                    "best_condition": x.best_condition(), "clean": x.clean,
                    "age_months": x.age_months, "earned": x.earned, "value": x.value(),
                    "repair_cost": x.repair_cost(), "upkeep": x.upkeep(), "fit": x.fit(),
                    "driven_by": self.shifts.values().find(|s| s.bus == x.id).map(|s| &s.player),
                })
            })
            .collect();
        let day = |d: &Day| {
            json!({
                "day": d.day, "km": d.km, "passengers": d.passengers, "lines": d.lines,
                "net": d.net(),
            })
        };
        json!({
            "name": b.name, "balance": b.balance, "loan": b.loan, "credit": b.credit(),
            "red_days": b.red_days, "fleet_value": b.fleet_value(),
            "fare": b.fare, "wage_km": b.wage_km, "wash_cost": WASH,
            "prices": {
                "midi": Size::Midi.price(), "solo": Size::Solo.price(),
                "articulated": Size::Articulated.price(), "month_value": MONTH_VALUE,
            },
            "buses": buses, "drivers": b.drivers, "today": day(&b.today),
            "days": b.days.iter().map(day).collect::<Vec<_>>(),
            "ledger": b.ledger.iter().rev().take(100).collect::<Vec<_>>(),
        })
    }
}

fn slashes(file: &str) -> String {
    file.replace('\\', "/")
}

/// The record of a driver, made at their first shift (so many at most: a name is free to
/// invent).
fn driver_of<'a>(drivers: &'a mut BTreeMap<String, Driver>, name: &str) -> Option<&'a mut Driver> {
    if name.is_empty() || (drivers.len() >= DRIVERS_MAX && !drivers.contains_key(name)) {
        return None;
    }
    Some(drivers.entry(name.into()).or_default())
}

#[cfg(test)]
#[path = "business_tests.rs"]
mod tests;
