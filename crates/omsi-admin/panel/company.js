// The company of the server (company = 1 in server.cfg): its account, its debt, its fleet and
// its drivers. Loaded before panel.js, whose helpers ($, t, S, op, may, api, confirmThen) it
// uses once the page runs. Every text from the server is shown with textContent.
"use strict";

const company = {
  view: null,

  texts: {
    en: {
      company: "Company", coName: "Company name", coRename: "Rename", coOverview: "Account", coBank: "Bank", coRates: "Fare and wage",
      coBalance: "Balance", coLoan: "Debt", coCredit: "The bank still lends", coFleetValue: "Fleet value", coToday: "Result today", coRed: "Days in the red",
      coDrivenToday: "Driven today", coAmount: "Amount", coBorrow: "Borrow", coRepay: "Pay back",
      coBankHint: "The debt costs 0.2 % a day. After 7 days in a row below zero the bank lends no more.",
      coFare: "Fare of a passenger", coWage: "Driver's wage per km", coMarket: "Buy a bus", coFile: "Bus file", coNumber: "Fleet number",
      coSize: "Size", midi: "Midi", solo: "Standard", articulated: "Articulated", coAge: "Age (months, 0 = new)", coAgeHead: "Age", coPrice: "Price", coBuy: "Buy",
      coMarketHint: "Players who drive this bus file earn for the company. A bus ages one month for each day the server runs.",
      coFleet: "Fleet", coNoBuses: "No buses yet: buy the first one.", coCondition: "Condition", coClean: "Cleanliness", coKm: "km", coValue: "Value", coEarned: "Result",
      coState: "State", coActions: "Actions", coInDepot: "in the depot", coUnfit: "out of order", coDrivenBy: "driven by {name}", coFor: "Kept for", coAnyone: "anyone",
      coWash: "Wash", coRepair: "Repair ({cost})", coSell: "Sell", coMonths: "{n} months", coBus: "Bus",
      coDrivers: "Drivers", coNoDrivers: "Nobody has driven for the company yet.", coDriver: "Driver", coShifts: "Shifts", coPassengers: "Passengers", coWages: "Earned",
      coDays: "Last days", coDay: "Day", coIn: "In", coOut: "Out", coNet: "Result", coLedger: "Account movements", coNoLedger: "No movements yet.",
      confirmSell: "Sell {bus} for {price}?", confirmBorrow: "Borrow {amount}?", confirmBuy: "Buy {bus} for {price}?",
      kind_bus: "bus bought", kind_sale: "bus sold", kind_wash: "wash", kind_repair: "repair", kind_loan: "loan", kind_repayment: "loan paid back",
      kind_upkeep: "fleet upkeep", kind_interest: "interest", kind_shift: "shift",
    },
    pt: {
      company: "Empresa", coName: "Nome da empresa", coRename: "Renomear", coOverview: "Conta", coBank: "Banco", coRates: "Tarifa e salário",
      coBalance: "Saldo", coLoan: "Dívida", coCredit: "O banco ainda empresta", coFleetValue: "Valor da frota", coToday: "Resultado de hoje", coRed: "Dias no vermelho",
      coDrivenToday: "Rodado hoje", coAmount: "Valor", coBorrow: "Pegar empréstimo", coRepay: "Pagar dívida",
      coBankHint: "A dívida custa 0,2 % por dia. Depois de 7 dias seguidos no vermelho, o banco não empresta mais.",
      coFare: "Tarifa por passageiro", coWage: "Salário do motorista por km", coMarket: "Comprar ônibus", coFile: "Arquivo do ônibus", coNumber: "Número de frota",
      coSize: "Tamanho", midi: "Micro/Midi", solo: "Convencional", articulated: "Articulado", coAge: "Idade (meses, 0 = novo)", coAgeHead: "Idade", coPrice: "Preço", coBuy: "Comprar",
      coMarketHint: "Quem dirige este arquivo de ônibus ganha para a empresa. O ônibus envelhece um mês a cada dia em que o servidor roda.",
      coFleet: "Frota", coNoBuses: "Nenhum ônibus ainda: compre o primeiro.", coCondition: "Conservação", coClean: "Limpeza", coKm: "km", coValue: "Valor", coEarned: "Resultado",
      coState: "Situação", coActions: "Ações", coInDepot: "na garagem", coUnfit: "fora de serviço", coDrivenBy: "com {name}", coFor: "Reservado para", coAnyone: "qualquer um",
      coWash: "Lavar", coRepair: "Consertar ({cost})", coSell: "Vender", coMonths: "{n} meses", coBus: "Ônibus",
      coDrivers: "Motoristas", coNoDrivers: "Ninguém dirigiu para a empresa ainda.", coDriver: "Motorista", coShifts: "Turnos", coPassengers: "Passageiros", coWages: "Ganhou",
      coDays: "Últimos dias", coDay: "Dia", coIn: "Entrou", coOut: "Saiu", coNet: "Resultado", coLedger: "Movimentos da conta", coNoLedger: "Nenhum movimento ainda.",
      confirmSell: "Vender {bus} por {price}?", confirmBorrow: "Pegar {amount} emprestado?", confirmBuy: "Comprar {bus} por {price}?",
      kind_bus: "compra de ônibus", kind_sale: "venda de ônibus", kind_wash: "lavagem", kind_repair: "conserto", kind_loan: "empréstimo", kind_repayment: "pagamento da dívida",
      kind_upkeep: "manutenção da frota", kind_interest: "juros", kind_shift: "turno",
    },
  },

  money(n) {
    return Math.round(n).toLocaleString(document.documentElement.lang);
  },

  label(b) {
    const file = b.bus.split("/").pop();
    return b.number ? b.number + " (" + file + ")" : file;
  },

  // What a bus of this size and age costs, as the server reckons it.
  price(prices, size, months) {
    return Math.round(prices[size] * Math.max(Math.pow(prices.month_value, months), 0.05));
  },

  async refresh() {
    const r = await api("GET", "/api/admin/company");
    if (r && r.status === 200) company.view = r.data.company;
  },

  order(action, body) {
    return op(Object.assign({ op: "company", action }, body));
  },

  row(cells, head) {
    const tr = document.createElement("tr");
    for (const c of cells) {
      const cell = document.createElement(head ? "th" : "td");
      if (head) cell.scope = "col";
      if (c instanceof Node) cell.append(c);
      else cell.textContent = c;
      tr.append(cell);
    }
    return tr;
  },

  table(id, head, rows, empty) {
    const table = $(id);
    if (!rows.length) {
      table.replaceChildren(company.row([empty]));
      return;
    }
    const thead = document.createElement("thead"), tbody = document.createElement("tbody");
    thead.append(company.row(head, true));
    tbody.append(...rows);
    table.replaceChildren(thead, tbody);
  },

  meter(value, name) {
    const box = document.createElement("span"), m = document.createElement("meter");
    Object.assign(m, { min: 0, max: 100, low: 25, high: 60, optimum: 100, value });
    m.setAttribute("aria-label", name);
    box.append(m, " " + Math.round(value) + " %");
    return box;
  },

  button(bus, key, text, perm, off, then) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.dataset.key = bus.id + key;
    b.disabled = off || !may(perm);
    b.addEventListener("click", then);
    return b;
  },

  keptFor(bus) {
    const sel = document.createElement("select");
    sel.dataset.key = bus.id + "for";
    sel.setAttribute("aria-label", t("coFor"));
    sel.disabled = !may("dispatch");
    const names = new Set([bus.driver, ...S.players.map((p) => p.name), ...Object.keys(company.view.drivers)]);
    names.delete("");
    sel.append(new Option(t("coAnyone"), ""), ...[...names].map((n) => new Option(n, n)));
    sel.value = bus.driver;
    sel.addEventListener("change", () => { sel.blur(); company.order("assign", { id: bus.id, driver: sel.value }); });
    return sel;
  },

  busRow(b) {
    const out = !!b.driven_by;
    const acts = document.createElement("div");
    acts.className = "row";
    acts.append(
      company.button(b, "wash", t("coWash"), "dispatch", out || b.clean >= 99.5, () => company.order("wash", { id: b.id })),
      company.button(b, "repair", t("coRepair", { cost: company.money(b.repair_cost) }), "world", out || b.repair_cost <= 0, () => company.order("repair", { id: b.id })),
      company.button(b, "sell", t("coSell"), "world", out, () => confirmThen(t("confirmSell", { bus: company.label(b), price: company.money(b.value) }), () => company.order("sell", { id: b.id }))),
    );
    acts.lastChild.className = "danger";
    const state = out ? t("coDrivenBy", { name: b.driven_by }) : t(b.fit ? "coInDepot" : "coUnfit");
    return company.row([
      company.label(b), state, company.meter(b.condition, t("coCondition")), company.meter(b.clean, t("coClean")), t("coMonths", { n: b.age_months }),
      company.money(b.km), company.money(b.value), company.money(b.earned), company.keptFor(b), acts,
    ]);
  },

  renderFleet() {
    const table = $("co-fleet"), focus = document.activeElement;
    const key = table.contains(focus) ? focus.dataset.key : "";
    // (a list that is open stays open)
    if (key && focus.tagName === "SELECT") return;
    company.table("co-fleet", ["coBus", "coState", "coCondition", "coClean", "coAgeHead", "coKm", "coValue", "coEarned", "coFor", "coActions"].map((k) => t(k)),
      company.view.buses.map(company.busRow), t("coNoBuses"));
    if (key) [...table.querySelectorAll("[data-key]")].find((e) => e.dataset.key === key)?.focus();
  },

  render() {
    const v = company.view;
    $("company").hidden = !v;
    if (!v) return;
    $("co-title").textContent = v.name || "";
    const dl = $("co-facts");
    dl.replaceChildren();
    fact(dl, t("coBalance"), company.money(v.balance));
    fact(dl, t("coLoan"), company.money(v.loan));
    fact(dl, t("coCredit"), company.money(v.credit));
    fact(dl, t("coFleetValue"), company.money(v.fleet_value));
    fact(dl, t("coToday"), company.money(v.today.net));
    fact(dl, t("coDrivenToday"), company.money(v.today.km) + " km · " + v.today.passengers + " " + t("coPassengers").toLowerCase());
    if (v.red_days) fact(dl, t("coRed"), String(v.red_days));
    dl.firstChild.nextSibling.className = v.balance < 0 ? "minus" : "";
    // (the inputs keep what the admin is typing: they are filled once)
    for (const [id, value] of [["co-name", v.name], ["co-fare", v.fare], ["co-wage", v.wage_km]]) {
      if (!$(id).value) $(id).value = value;
    }
    company.renderPrice();
    $("co-files").replaceChildren(...[...new Set([...S.players.map((p) => p.vehicle), ...v.buses.map((b) => b.bus)])].filter(Boolean).map((f) => new Option(f)));
    company.renderFleet();
    company.table("co-drivers", ["coDriver", "coShifts", "coKm", "coPassengers", "coWages"].map((k) => t(k)),
      Object.entries(v.drivers).sort((a, b) => b[1].km - a[1].km).map(([name, d]) => company.row([name, d.shifts, company.money(d.km), d.passengers, company.money(d.earned)])), t("coNoDrivers"));
    company.table("co-days", ["coDay", "coIn", "coOut", "coNet", "coKm", "coPassengers"].map((k) => t(k)),
      [...v.days, v.today].reverse().map((d) => {
        const sums = Object.values(d.lines);
        const side = (keep) => company.money(sums.filter(keep).reduce((a, n) => a + n, 0));
        return company.row([new Date(d.day * 86400000).toLocaleDateString(document.documentElement.lang, { timeZone: "UTC" }), side((n) => n > 0), side((n) => n < 0), company.money(d.net), company.money(d.km), d.passengers]);
      }), "");
    company.renderLedger();
  },

  renderPrice() {
    const months = Number($("co-months").value);
    const ok = Number.isInteger(months) && months >= 0 && months <= 240;
    $("co-price").textContent = company.view && ok ? company.money(company.price(company.view.prices, $("co-size").value, months)) : "—";
    return ok;
  },

  renderLedger() {
    const ul = $("co-ledger");
    ul.replaceChildren();
    const line = (text, meta) => {
      const li = document.createElement("li");
      li.textContent = text;
      if (meta) {
        const m = document.createElement("div");
        m.className = "meta";
        m.textContent = meta;
        li.append(m);
      }
      ul.append(li);
    };
    if (!company.view.ledger.length) line(t("coNoLedger"));
    for (const e of company.view.ledger) {
      line((e.amount > 0 ? "+" : "") + company.money(e.amount) + " · " + t("kind_" + e.kind) + (e.text ? " · " + e.text : ""),
        new Date(e.at * 1000).toLocaleString(document.documentElement.lang) + " · " + t("coBalance") + " " + company.money(e.balance));
    }
  },

  wire() {
    const on = (id, then) => $(id).addEventListener("submit", (ev) => { ev.preventDefault(); then(ev); });
    on("co-name-form", () => company.order("rename", { name: $("co-name").value.trim() }));
    on("co-rates-form", () => company.order("rates", { fare: Number($("co-fare").value), wage_km: Number($("co-wage").value) }));
    on("co-bank-form", (ev) => {
      const amount = Number($("co-amount").value);
      const send = (action) => { company.order(action, { amount }); $("co-amount").value = ""; };
      if (ev.submitter && ev.submitter.id === "co-repay") send("repay");
      else confirmThen(t("confirmBorrow", { amount: company.money(amount) }), () => send("borrow"));
    });
    on("co-buy-form", () => {
      if (!company.renderPrice()) return;
      const bus = $("co-file").value.trim(), number = $("co-number").value.trim();
      confirmThen(t("confirmBuy", { bus: company.label({ bus, number }), price: $("co-price").textContent }), () => {
        company.order("buy", { bus, number, size: $("co-size").value, months: Number($("co-months").value) });
        $("co-number").value = "";
      });
    });
    ["co-size", "co-months"].forEach((id) => $(id).addEventListener("input", company.renderPrice));
  },
};
