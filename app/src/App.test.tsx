import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { App } from "./App";

afterEach(() => {
  cleanup();
  clearMocks();
});

test("shows the limit that Rust sends", async () => {
  mockIPC((command) => (command === "max_daily_minutes" ? 60 : undefined));
  render(<App />);
  expect(
    await screen.findByText("At most 60 minutes of games a day."),
  ).toBeTruthy();
});

test("says so when Rust does not answer", async () => {
  mockIPC(() => {
    throw new Error("no answer");
  });
  render(<App />);
  expect(await screen.findByRole("alert")).toBeTruthy();
});
