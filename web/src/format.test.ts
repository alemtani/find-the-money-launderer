import { describe, expect, it } from "vitest";
import type { GameView } from "./api/generated/GameView";
import type { TxnView } from "./api/generated/TxnView";
import {
  accountName,
  formatAmount,
  formatPayment,
  formatTime,
  ownAccountLabel,
  usdEquivalent,
} from "./format";

describe("formatTime", () => {
  it("writes a minute of the day as HH:MM", () => {
    expect(formatTime(0)).toBe("00:00");
    expect(formatTime(40)).toBe("00:40"); // t36, the fixture's cash-out
    expect(formatTime(360)).toBe("06:00"); // t01
    expect(formatTime(1439)).toBe("23:59");
  });
});

describe("formatAmount", () => {
  it("writes the amount in its currency, to two decimals", () => {
    expect(formatAmount(1000, "GBP")).toBe("£1,000.00");
    expect(formatAmount(1000, "AUD")).toBe("A$1,000.00");
    expect(formatAmount(2000, "EUR")).toBe("€2,000.00");
    expect(formatAmount(1500, "USD")).toBe("US$1,500.00");
    // Intl puts a no-break space between a currency code and the number.
    expect(formatAmount(0.5, "BTC")).toBe("BTC\u00a00.50");
  });
});

describe("accountName", () => {
  // Only the fields accountName reads; the rest of the view doesn't matter here.
  const view = {
    clients: [
      {
        id: "A",
        name: "The Wheatsheaf",
        accounts: [{ id: "acc_a1", number: "10-00-01 41000001", bank_name: "Fixture Bank" }],
      },
      {
        id: "D",
        name: "Fixture Town FC",
        accounts: [
          { id: "acc_d1", number: "1", bank_name: "Fixture Bank" },
          { id: "acc_d2", number: "2", bank_name: "Fixture Bank" },
        ],
      },
    ],
    counterparties: [
      { account: "acc_x_flour", name: "Millers Flour", number: "3", bank_name: "Northgate" },
    ],
  } as unknown as GameView;

  it("names a client's account after the client", () => {
    expect(accountName(view, "acc_a1")).toBe("The Wheatsheaf");
    expect(accountName(view, "acc_d2")).toBe("Fixture Town FC");
  });

  it("names an external account after its counterparty", () => {
    expect(accountName(view, "acc_x_flour")).toBe("Millers Flour");
  });

  it("falls back to the account ID for an account the view doesn't name", () => {
    expect(accountName(view, "acc_unknown")).toBe("acc_unknown");
  });
});

describe("formatPayment", () => {
  it("writes each payment format as a word", () => {
    expect(formatPayment("cash")).toBe("Cash");
    expect(formatPayment("credit_card")).toBe("Credit card");
    expect(formatPayment("ach")).toBe("ACH");
    expect(formatPayment("wire")).toBe("Wire");
  });
});

describe("usdEquivalent", () => {
  // Fixture rates (EXPECTED.md): GBP 1.25, EUR 1.1, AUD 0.7 USD per unit.
  it("gives the USD the server worked out for an amount in another currency", () => {
    expect(usdEquivalent(1250, "GBP")).toBe("≈ US$1,250.00"); // t01's £1,000
    expect(usdEquivalent(2200, "EUR")).toBe("≈ US$2,200.00"); // t26's €2,000 received
    expect(usdEquivalent(700, "AUD")).toBe("≈ US$700.00"); // t03's A$1,000
  });

  it("is nothing for an amount already in USD", () => {
    expect(usdEquivalent(1500, "USD")).toBeNull(); // t36
  });
});

describe("ownAccountLabel", () => {
  // The fixture's clients C (one account) and D (two), and the transactions that stay with them.
  const view = {
    clients: [
      { id: "C", name: "Fixture School of Motoring", accounts: [{ id: "acc_c1" }] },
      { id: "D", name: "Testmoor Athletic FC", accounts: [{ id: "acc_d1" }, { id: "acc_d2" }] },
    ],
    counterparties: [],
  } as unknown as GameView;
  const txn = (from: string, to: string, paid: string, received: string) =>
    ({ from, to, currency_paid: paid, currency_received: received }) as unknown as TxnView;

  it("calls a change of currency within one account a conversion", () => {
    expect(ownAccountLabel(view, txn("acc_c1", "acc_c1", "GBP", "EUR"))).toBe(
      "Own account: conversion",
    ); // t26
  });

  it("calls a same-currency move within one account a sweep", () => {
    expect(ownAccountLabel(view, txn("acc_c1", "acc_c1", "GBP", "GBP"))).toBe("Own account: sweep");
  });

  it("calls a move between two of one client's accounts a transfer", () => {
    expect(ownAccountLabel(view, txn("acc_d1", "acc_d2", "GBP", "GBP"))).toBe(
      "Own account: transfer",
    ); // t31
  });

  it("is nothing when the money leaves the client", () => {
    expect(ownAccountLabel(view, txn("acc_c1", "acc_x_r1", "EUR", "EUR"))).toBeNull(); // t27
    expect(ownAccountLabel(view, txn("acc_x_b1", "acc_d1", "GBP", "GBP"))).toBeNull(); // t13
    expect(ownAccountLabel(view, txn("acc_c1", "acc_d1", "GBP", "GBP"))).toBeNull();
  });
});
