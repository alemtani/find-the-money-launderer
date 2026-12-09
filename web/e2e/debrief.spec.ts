import { expect, type Page, test } from "@playwright/test";

// The deterministic debrief (PRD §3.6), after catching the launderer at the end of day 2.
// Expected values are worked out by hand from fixtures/scenarios/fixture/EXPECTED.md and v1.json:
// the launderer is C, Fixture School of Motoring; the cash-out is t36 at 00:40 on day 4; C's
// transactions through day 4 are t05, t06, t17, t18, t19, t26, t27, t30, t35 and t36, of which
// t06, t18, t19, t26, t27, t35 and t36 are laundering; the decoys are A, D, E and F.

const shot = (page: Page, name: string, project: string) =>
  page.screenshot({ path: `test-results/screenshots/${name}-${project}.png`, fullPage: true });

const rows = (page: Page) => page.getByRole("table", { name: "Transactions" }).locator("tbody tr");

async function catchCOnDay2(page: Page) {
  await page.goto("/");
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByRole("button", { name: "Start day 1" }).click();
  await page.getByRole("button", { name: "End day" }).click();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Day 2 · Friday");
  await page.getByRole("tab", { name: "Fixture School of Motoring" }).click();
  await page.getByRole("button", { name: "File SAR on Fixture School of Motoring" }).click();
  await page.getByLabel("Why (optional)").fill("Strangers paying in once.");
  await page.getByRole("button", { name: "Confirm SAR" }).click();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Nicked. [leak:verdict-caught]");
  await page.getByRole("link", { name: "See the debrief" }).click();
}

test("the debrief reveals the launderer, the pattern and what you could have seen", async ({
  page,
}, info) => {
  await catchCOnDay2(page);
  await expect(page.getByText("Caught · ended on day 2")).toBeVisible();
  await expect(
    page.getByText(
      "The launderer was Fixture School of Motoring. The last payment went out at 00:40 on day 4.",
    ),
  ).toBeVisible();

  // The typology's text is shown on request.
  const typology = page.getByText(/^Gather-scatter: money is gathered/);
  await expect(typology).toBeHidden();
  await page.getByText("The pattern: gather-scatter").click();
  await expect(typology).toBeVisible();

  await expect(page.getByRole("heading", { name: "What Fixture School of Motoring was doing" }))
    .toBeVisible();
  await expect(page.getByRole("list", { name: "What changed" }).getByRole("listitem"))
    .toHaveCount(2);

  const walkthrough = page.getByRole("list", { name: "When you could have noticed" });
  await expect(walkthrough.getByRole("listitem")).toHaveCount(4);
  await expect(walkthrough.getByRole("listitem").last()).toHaveText(
    "Day 4: Cash-out: dollars go to a new recipient at 00:40. [leak:walkthrough-4]",
  );

  const sars = page.getByRole("list", { name: "Your SARs" }).getByRole("listitem");
  await expect(sars).toHaveCount(1);
  await expect(sars.first()).toContainText("Day 2 · Fixture School of Motoring · Right");
  await expect(sars.first()).toContainText("“Strangers paying in once.”");

  const decoys = page.getByRole("list", { name: "The ones that only looked suspicious" });
  await expect(decoys.getByRole("listitem")).toHaveCount(4);
  await expect(decoys.getByRole("listitem").first()).toContainText(
    "Test Street BakeryLooked suspicious: Lots of cash means suspicious.Not a red flag here: " +
      "The same cash payment to the same supplier every day. [leak:decoy-A]",
  );

  // C's history runs to the cash-out, day 4 first and in time order within a day (t35 at 00:30,
  // then t36), with the laundering rows marked.
  await expect(rows(page)).toHaveCount(10);
  await expect(rows(page).nth(1)).toContainText(
    "400:40Fixture School of MotoringLiberty Instructor Academy Test",
  );
  await expect(rows(page).filter({ hasText: "Laundering" })).toHaveCount(7);
  await expect(page.locator("tr.laundering")).toHaveCount(7);
  await shot(page, "debrief-caught", info.project.name);
});
