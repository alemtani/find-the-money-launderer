import { expect, type Page, test } from "@playwright/test";

// Help (BACKLOG.md, M2.4): one static page, reachable from the case list and from every game
// screen, whose Back returns to where it was opened.

const shot = (page: Page, name: string, project: string) =>
  page.screenshot({
    path: `test-results/screenshots/${name}-${project}.png`,
    fullPage: true,
  });

const SECTIONS = [
  "About this game",
  "How to play",
  "Reading a transaction",
  "Red flags vs. traps",
  "Glossary",
  "Real-world terms not in this game",
  "How this differs from a real bank",
  "Data and credit",
];

test("help opens from the case list, holds every section, and Back returns", async ({
  page,
}, info) => {
  await page.goto("/");
  await page.getByRole("link", { name: "About the game and how to play" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Help");
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(SECTIONS);
  await expect(
    page.getByRole("link", { name: "Community Data License Agreement" }),
  ).toHaveAttribute("href", "https://cdla.dev/sharing-1-0/");
  await shot(page, "help-top", info.project.name);

  // The contents move down the page without leaving it.
  await page
    .getByRole("navigation", { name: "Contents" })
    .getByRole("button", { name: "Glossary" })
    .click();
  await expect(page.getByRole("heading", { name: "Glossary", level: 2 })).toBeInViewport();
  await expect(page).toHaveURL(/#\/help$/);
  await shot(page, "help-glossary", info.project.name);

  await page.getByRole("button", { name: "Back" }).click();
  await expect(page.getByRole("heading", { name: "Your cases" })).toBeVisible();
});

test("help opens from the day view, and Back returns to the open tab", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByRole("button", { name: "Start day 1" }).click();
  await page.getByRole("tab", { name: "Fixture School of Motoring", exact: true }).click();

  await page.getByRole("link", { name: "Help" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Help");
  await page.getByRole("button", { name: "Back" }).click();

  await expect(page.getByRole("heading", { level: 2 }).first()).toHaveText("Day 1 · Thursday");
  await expect(
    page.getByRole("tab", { name: "Fixture School of Motoring", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
});

test("a cold reopen after help returns to the screen help was opened from", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "About the game and how to play" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Help");
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Your cases" })).toBeVisible();
});
