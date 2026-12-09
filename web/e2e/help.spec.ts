import { expect, type Page, test } from "@playwright/test";

// Help (BACKLOG.md, M2.4): static pages behind a menu, reachable from the case list and from every
// game screen, whose Back returns to where it was opened.

const shot = (page: Page, name: string, project: string) =>
  page.screenshot({ path: `test-results/screenshots/${name}-${project}.png`, fullPage: true });

const title = (page: Page) => page.getByRole("heading", { level: 1 });
const sections = (page: Page) => page.locator("summary");

async function openPage(page: Page, name: string) {
  await page.getByRole("button", { name: "Help menu" }).click();
  await page.getByRole("navigation", { name: "Help menu" }).getByRole("button", { name }).click();
  await expect(title(page)).toHaveText(name);
}

test("help opens on Getting started, with How to play open and the rest folded", async ({
  page,
}, info) => {
  await page.goto("/");
  await page.getByRole("link", { name: "About the game and how to play" }).click();
  await expect(title(page)).toHaveText("Getting started");
  await expect(sections(page)).toHaveText(["How to play", "Reading a transaction"]);
  await expect(page.getByText("One day at a time.")).toBeVisible();
  await expect(page.getByRole("table", { name: "Example transaction" })).toBeHidden();
  await shot(page, "help-getting-started", info.project.name);

  await page.getByText("Reading a transaction").click();
  await expect(page.getByRole("table", { name: "Example transaction" })).toBeVisible();
});

test("the menu leads to each page", async ({ page }, info) => {
  await page.goto("/#/help");
  await page.getByRole("button", { name: "Help menu" }).click();
  await shot(page, "help-menu", info.project.name);
  await page.getByRole("button", { name: "Help menu" }).click();

  await openPage(page, "Strategy");
  await expect(sections(page)).toHaveText([
    "Red flags",
    "Traps: suspicious-looking, often innocent",
    "Tips",
  ]);
  await shot(page, "help-strategy", info.project.name);

  await openPage(page, "Learn more");
  await expect(sections(page)).toHaveText([
    "Glossary",
    "Payment formats",
    "Laundering patterns",
    "How this differs from a real bank",
    "Future extensions",
  ]);
  await page.getByText("Future extensions").click();
  await expect(page.getByText("Know your customer (KYC).")).toBeVisible();
  await shot(page, "help-learn-more", info.project.name);

  await openPage(page, "Acknowledgments");
  await expect(
    page.getByRole("link", { name: "Community Data License Agreement" }),
  ).toHaveAttribute("href", "https://cdla.dev/sharing-1-0/");
});

test("Back from help returns to the case list", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "About the game and how to play" }).click();
  await page.getByRole("button", { name: "Back" }).click();
  await expect(page.getByRole("heading", { name: "Your cases" })).toBeVisible();
});

test("help opens from the day view, and Back returns to the open tab", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByRole("button", { name: "Start day 1" }).click();
  await page.getByRole("tab", { name: "Fixture School of Motoring", exact: true }).click();

  await page.getByRole("link", { name: "Help" }).click();
  await expect(title(page)).toHaveText("Getting started");
  await page.getByRole("button", { name: "Back" }).click();

  await expect(page.getByRole("heading", { level: 2 }).first()).toHaveText("Day 1 · Thursday");
  await expect(
    page.getByRole("tab", { name: "Fixture School of Motoring", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
});

test("a cold reopen after help returns to the screen help was opened from", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "About the game and how to play" }).click();
  await expect(title(page)).toHaveText("Getting started");
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Your cases" })).toBeVisible();
});
