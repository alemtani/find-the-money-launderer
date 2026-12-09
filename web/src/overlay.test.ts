import { describe, expect, it } from "vitest";
import { overlayOf } from "./overlay";

describe("overlayOf", () => {
  it("reads the overlay a history entry names", () => {
    expect(overlayOf({ overlay: "briefing" })).toBe("briefing");
    expect(overlayOf({ overlay: "help" })).toBe("help");
  });

  it("is none for an entry without one, or with one it doesn't know", () => {
    expect(overlayOf(null)).toBeNull();
    expect(overlayOf({})).toBeNull();
    expect(overlayOf({ overlay: "debrief" })).toBeNull();
  });
});
