use super::*;

const DAY: u64 = 86_400;
const FILE: &str = "Vehicles/MAN_SD200/MAN_SD77.bus";

fn buy(b: &mut Business, number: &str, months: u32) -> String {
    b.apply(
        &Order::Buy {
            bus: FILE.into(),
            number: number.into(),
            size: Size::Solo,
            months,
        },
        DAY,
    )
    .unwrap();
    b.buses.last().unwrap().id.clone()
}

/// An office with a file of its own, gone with the test.
struct Desk(Office);

impl Desk {
    fn new(name: &str) -> Desk {
        let p = std::env::temp_dir().join(format!("omsi-business-{name}-{}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        Desk(Office::open(&p).unwrap())
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0.path);
    }
}

fn seen(conn: u64, x: f64, passengers: u32) -> Seen<'static> {
    Seen {
        conn,
        player: "Ana",
        bus: "vehicles\\man_sd200\\MAN_SD77.bus",
        on_tour: true,
        passengers,
        x,
        y: 0.0,
    }
}

#[test]
fn a_bus_is_bought_and_sold_without_a_profit() {
    let mut b = Business::default();
    let id = buy(&mut b, "101", 0);
    assert_eq!(b.balance, START_BALANCE - 60_000);
    // the number is taken, and there is no money for another new one
    let again = |number: &str| Order::Buy {
        bus: FILE.into(),
        number: number.into(),
        size: Size::Solo,
        months: 0,
    };
    assert!(b.apply(&again("101"), DAY).is_err());
    assert!(b.apply(&again("102"), DAY).is_err());
    b.apply(&Order::Sell { id }, DAY).unwrap();
    assert!(b.buses.is_empty());
    assert_eq!(b.balance, START_BALANCE);
    // a used one never sells for more than it cost, repaired or not
    for months in [1, 60, 120, 240] {
        let before = b.balance;
        let id = buy(&mut b, "", months);
        let _ = b.apply(&Order::Repair { id: id.clone() }, DAY);
        b.apply(&Order::Sell { id }, DAY).unwrap();
        assert!(b.balance <= before, "{months}");
    }
}

#[test]
fn only_a_bus_file_is_bought() {
    let mut b = Business::default();
    for bad in [
        "",
        "Vehicles/../x.bus",
        "C:/x.bus",
        "maps/x.bus",
        "Vehicles/x.cfg",
    ] {
        let o = Order::Buy {
            bus: bad.into(),
            number: String::new(),
            size: Size::Midi,
            months: 0,
        };
        assert!(b.apply(&o, DAY).is_err(), "{bad}");
    }
    assert_eq!(b, Business::default());
}

#[test]
fn the_bank_lends_so_much_and_takes_it_back() {
    let mut b = Business::default();
    assert!(b.apply(&Order::Borrow { amount: CREDIT + 1 }, DAY).is_err());
    assert!(b.apply(&Order::Borrow { amount: -5 }, DAY).is_err());
    b.apply(&Order::Borrow { amount: CREDIT }, DAY).unwrap();
    assert_eq!((b.loan, b.credit()), (CREDIT, 0));
    // (more than is owed: only what is owed)
    b.apply(&Order::Repay { amount: AMOUNT_MAX }, DAY).unwrap();
    assert_eq!((b.loan, b.balance), (0, START_BALANCE));
    assert!(b.apply(&Order::Repay { amount: 1 }, DAY).is_err());
    b.red_days = RED_DAYS;
    assert_eq!(b.credit(), 0);
}

#[test]
fn a_day_ages_the_fleet_and_costs_upkeep_and_interest() {
    let mut b = Business::default();
    b.turn_to(100, 100 * DAY);
    buy(&mut b, "1", 0);
    b.apply(&Order::Borrow { amount: 10_000 }, DAY).unwrap();
    let before = b.balance;
    // (the server was off for days: one day is closed, not each)
    b.turn_to(107, 107 * DAY);
    assert_eq!(b.balance, before - 15 - 20);
    assert_eq!(b.buses[0].age_months, 1);
    assert_eq!(b.buses[0].condition, 99.75);
    assert_eq!((b.days.len(), b.today.day), (1, 107));
    // the bus and the loan are no loss and no profit
    assert_eq!(b.days[0].net(), -35);
    // the clock going back changes nothing
    let same = b.clone();
    b.turn_to(90, 90 * DAY);
    assert_eq!(b, same);
    b.balance = -1_000;
    b.turn_to(108, 108 * DAY);
    assert_eq!(b.red_days, 1);
}

#[test]
fn a_drive_earns_wears_and_dirties() {
    let mut d = Desk::new("drive");
    let id = buy(&mut d.0.business, "101", 0);
    let start = d.0.business.balance;
    let t0 = Instant::now();
    let at = |s: u64| t0 + Duration::from_secs(s);
    let say = d.0.tick(at(0), DAY, &[seen(7, 0.0, 0)]);
    assert!(say[0].1.contains("101"), "{say:?}");
    // 10 km at 20 m/s, 20 passengers from the first look on
    for s in 1..=500 {
        assert!(d.0.tick(at(s), DAY + s, &[seen(7, s as f64 * 20.0, 20)]).is_empty());
    }
    // nobody sells it from under the driver
    assert!(d.0.order(&Order::Sell { id: id.clone() }, DAY).is_err());
    d.0.tick(at(501), DAY + 501, &[]);
    let b = d.0.business();
    let bus = &b.buses[0];
    assert!((bus.km - 10.0).abs() < 1e-6, "{}", bus.km);
    assert!((bus.condition - 99.5).abs() < 1e-6 && bus.clean < 97.0);
    // 60 fares + 20 contract - 4.5 energy - 8 wages, in whole units
    let made = b.balance - start;
    assert!((66..=69).contains(&made), "{made}");
    let last = b.ledger.back().unwrap();
    assert_eq!((last.kind.as_str(), last.amount), ("shift", made));
    let ana = &b.drivers["Ana"];
    assert_eq!((ana.shifts, ana.passengers), (1, 20));
    assert!((7..=8).contains(&ana.earned));
    // and it is all in the file
    assert_eq!(d.0.business.buses[0].id, id);
    d.0.close(DAY);
    let kept = Office::open(&d.0.path).unwrap();
    assert_eq!(kept.business().balance, d.0.business().balance);
    assert_eq!(kept.business().ledger, d.0.business().ledger);
}

#[test]
fn a_teleport_is_not_driven() {
    let mut d = Desk::new("teleport");
    buy(&mut d.0.business, "", 0);
    let t0 = Instant::now();
    d.0.tick(t0, DAY, &[seen(7, 0.0, 0)]);
    d.0.tick(t0 + Duration::from_secs(1), DAY, &[seen(7, 9_000.0, 0)]);
    d.0.tick(t0 + Duration::from_secs(2), DAY, &[seen(7, f64::NAN, 0)]);
    assert_eq!(d.0.business().buses[0].km, 0.0);
}

#[test]
fn a_bus_is_kept_for_its_driver_and_goes_to_one_player() {
    let mut d = Desk::new("assign");
    let id = buy(&mut d.0.business, "1", 0);
    let for_whom = |driver: &str| Order::Assign {
        id: id.clone(),
        driver: driver.into(),
    };
    d.0.order(&for_whom("Bia"), DAY).unwrap();
    let t0 = Instant::now();
    let say = d.0.tick(t0, DAY, &[seen(7, 0.0, 0)]);
    assert!(say[0].1.contains("does not count"), "{say:?}");
    // (told once)
    assert!(d.0.tick(t0, DAY, &[seen(7, 0.0, 0)]).is_empty());
    d.0.order(&for_whom("ana"), DAY).unwrap();
    let say = d.0.tick(t0, DAY, &[seen(7, 0.0, 0), seen(8, 0.0, 0)]);
    assert_eq!(say.len(), 2, "{say:?}");
    assert_eq!(d.0.shifts.len(), 1);
}

#[test]
fn a_worn_out_bus_stays_in_until_repaired() {
    let mut d = Desk::new("worn");
    let id = buy(&mut d.0.business, "1", 0);
    d.0.business.buses[0].condition = UNFIT - 1.0;
    d.0.tick(Instant::now(), DAY, &[seen(7, 0.0, 0)]);
    assert!(d.0.shifts.is_empty());
    d.0.order(&Order::Repair { id }, DAY).unwrap();
    d.0.tick(Instant::now(), DAY, &[seen(7, 0.0, 0)]);
    assert_eq!(d.0.shifts.len(), 1);
}

#[test]
fn a_file_that_cannot_be_read_is_left_alone() {
    let d = Desk::new("broken");
    for bad in ["{ half", "{\"schema\": 99}"] {
        std::fs::write(&d.0.path, bad).unwrap();
        assert!(Office::open(&d.0.path).is_err());
        assert_eq!(std::fs::read_to_string(&d.0.path).unwrap(), bad);
    }
}

#[test]
fn an_order_reads_from_the_panels_request() {
    let read = |v: Value| serde_json::from_value::<Order>(v);
    assert_eq!(
        read(json!({"op": "company", "action": "buy", "bus": FILE, "size": "articulated"}))
            .unwrap(),
        Order::Buy {
            bus: FILE.into(),
            number: String::new(),
            size: Size::Articulated,
            months: 0,
        }
    );
    let wash = read(json!({"op": "company", "action": "wash", "id": "a1"})).unwrap();
    assert!(wash.is_dispatch());
    assert!(!read(json!({"action": "borrow", "amount": 5})).unwrap().is_dispatch());
    assert!(read(json!({"action": "borrow", "amount": "5"})).is_err());
    assert!(read(json!({"action": "print_money"})).is_err());
}
