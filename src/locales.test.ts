import { expect, test } from "vitest";
import { m } from "./paraglide/messages.js";
import { getLocale } from "./paraglide/runtime.js";

test("the title defaults to English and has a Russian translation", () => {
  expect(getLocale()).toBe("en");
  expect(m.app_title()).toBe("Rainy 75 RT Configurator");
  expect(m.app_title({}, { locale: "ru" })).toBe("Конфигуратор Rainy 75 RT");
});
