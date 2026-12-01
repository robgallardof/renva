import { expect, test } from "@playwright/test";

test.use({ locale: "es-MX", colorScheme: "dark" });

test("loads clean workspace, runs WASM data conversion, and stays responsive on mobile", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));

  await page.goto("/");
  await expect(page.getByText("Worker Rust WASM")).toBeVisible();
  await expect(
    page.getByRole("heading", { name: /Suelta cualquier archivo/i }),
  ).toBeVisible();

  await page.getByRole("button", { name: "Datos y Docs", exact: true }).first().click();
  await page.locator("textarea").first().fill('{"app":"renva","local":true}');
  await page.getByRole("button", { name: "Convertir", exact: true }).click();
  await expect(page.locator("textarea").nth(1)).toHaveValue(/app: renva/);
  await expect(page.locator("textarea").nth(1)).toHaveValue(/local: true/);

  // Toggle theme and language
  await page.getByRole("button", { name: "Cambiar tema", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await page.getByRole("button", { name: "Idioma", exact: true }).click();
  await expect(page.getByText("Rust WASM Worker")).toBeVisible();

  // Verify narrow mobile viewport has zero horizontal overflow
  await page.setViewportSize({ width: 360, height: 740 });
  await expect(page.locator(".mobile-bottom-nav")).toBeVisible();
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),
  ).toBe(true);
  expect(errors).toEqual([]);
});
