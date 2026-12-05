import { expect, type Page, test } from "@playwright/test";

// C2: playing the fixture with End day alone, and resuming after a reload. Expected values are
// from fixtures/scenarios/fixture/EXPECTED.md ("Released transactions") and v1.json.

const shot = (page: Page, name: string, project: string) =>
  page.screenshot({ path: `test-results/screenshots/${name}-${project}.png`, fullPage: true });

const rows = (page: Page) => page.getByRole("table", { name: "Transactions" }).locator("tbody tr");

async function startTheCase(page: Page) {
  await page.goto("/");
  await expect(page.getByRole("listitem")).toHaveCount(1);
  await expect(page.getByRole("listitem")).toContainText(
    "Six on Fixture Street · Fixture Bank, United Kingdom",
  );
  await page.getByRole("button", { name: "Start" }).click();
  await expect(page.getByRole("heading", { name: "Six on Fixture Street" })).toBeVisible();
  await expect(page.getByText("Word is that one of your six clients")).toBeVisible();
}

async function endDay(page: Page, nextDay: string) {
  await page.getByRole("button", { name: "End day" }).click();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(nextDay);
}

test("plays the fixture to money_gone with End day alone", async ({ page }, testInfo) => {
  const project = testInfo.project.name;
  await startTheCase(page);
  await shot(page, "briefing", project);
  await page.getByRole("button", { name: "Start day 1" }).click();

  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Day 1 · Thursday");
  await expect(page.getByText("2 SARs left")).toBeVisible();
  await expect(rows(page)).toHaveCount(9);
  // t01: 06:00, Test Street Bakery pays Morning Flour Co £1,000 in cash.
  await expect(rows(page).first()).toHaveText(
    [
      "1",
      "06:00",
      "Test Street Bakery",
      "Morning Flour Co",
      "£1,000.00",
      "£1,000.00",
      "Cash",
      "BREAD ORDER",
    ].join(""),
  );

  await endDay(page, "Day 2 · Friday");
  await expect(rows(page)).toHaveCount(22);
  // The table scrolls sideways in its own box; the page never does, phone included.
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBe(0);
  await shot(page, "day-2", project);

  await endDay(page, "Day 3 · Saturday");
  await expect(rows(page)).toHaveCount(34);

  await page.getByRole("button", { name: "End day" }).click();
  await expect(page.getByRole("heading", { name: "Done a runner. [leak:verdict-money-gone]" }))
    .toBeVisible();
  await expect(page.getByRole("button", { name: "End day" })).toHaveCount(0);
  // Day 4 (the cash-out day) is never released to the game view.
  await expect(rows(page)).toHaveCount(34);
  await shot(page, "money-gone", project);
});

test("resumes the game after a reload", async ({ page }, testInfo) => {
  await startTheCase(page);
  await page.getByRole("button", { name: "Start day 1" }).click();
  await endDay(page, "Day 2 · Friday");

  await page.reload();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Day 2 · Friday");
  await expect(rows(page)).toHaveCount(22);

  await page.getByRole("link", { name: "Your cases" }).click();
  await expect(page.getByRole("button", { name: "Resume" })).toBeVisible();
  await shot(page, "case-list-resume", testInfo.project.name);
  await page.getByRole("button", { name: "Resume" }).click();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Day 2 · Friday");
});
