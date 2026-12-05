import { describe, expect, it } from "vitest";
import type { GameView } from "./api/generated/GameView";
import { accountName, formatAmount, formatPayment, formatTime } from "./format";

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
