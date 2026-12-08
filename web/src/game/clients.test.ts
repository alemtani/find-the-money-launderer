import { describe, expect, it } from "vitest";
import type { GameView } from "../api/generated/GameView";
import { clientTransactions, staleNotice } from "./clients";

// Fixture accounts and transactions (v1.json), only the fields clientTransactions reads.
const account = (id: string) => ({ id, number: id, bank_name: "Fixture Bank" });
const view = {
  clients: [
    { id: "A", accounts: [account("acc_a1")] },
    { id: "B", accounts: [account("acc_b1")] },
    { id: "C", accounts: [account("acc_c1")] },
    { id: "D", accounts: [account("acc_d1"), account("acc_d2")] },
  ],
  transactions: [
    { id: "t01", day: 1, from: "acc_a1", to: "acc_x_flour" },
    { id: "t04", day: 1, from: "acc_x_employer", to: "acc_b1" },
    { id: "t26", day: 3, from: "acc_c1", to: "acc_c1" },
    { id: "t29", day: 3, from: "acc_b1", to: "acc_a1" },
    { id: "t31", day: 3, from: "acc_d1", to: "acc_d2" },
  ],
} as unknown as GameView;
const ids = (client: string) =>
  clientTransactions(view, view.clients.find((c) => c.id === client)!).map((t) => t.id);

describe("clientTransactions", () => {
  it("keeps the transactions with either side in one of the client's accounts, in view order", () => {
    expect(ids("A")).toEqual(["t01", "t29"]); // paying out, then B paying A
    expect(ids("B")).toEqual(["t04", "t29"]); // paid in, then paying A
  });

  it("lists a transfer between a client's own accounts once", () => {
    expect(ids("C")).toEqual(["t26"]);
    expect(ids("D")).toEqual(["t31"]); // D's two accounts
  });
});

describe("staleNotice", () => {
  const named = {
    clients: [{ id: "A", name: "Test Street Bakery", accounts: [] }],
  } as unknown as GameView;
  const moved = "This game moved on in another tab.";

  it("names the action that wasn't applied, and a SAR's client", () => {
    expect(staleNotice(named, { type: "end_day" })).toBe(`${moved} Your End day wasn't applied.`);
    expect(staleNotice(named, { type: "file_sar", client: "A", reason: null })).toBe(
      `${moved} Your SAR on Test Street Bakery wasn't applied.`,
    );
    expect(staleNotice(named, { type: "give_up" })).toBe(`${moved} Your Give up wasn't applied.`);
  });
});
