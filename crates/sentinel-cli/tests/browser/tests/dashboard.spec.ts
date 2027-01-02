import { test, expect, Page } from "@playwright/test";

const PATH = "/dashboard.html";
const K8S_PROD_EU = "18:k8s.namespace.name|7:prod-eu";
const SERVICE_FINANCE = "17:service.namespace|7:finance";

async function loadDashboard(page: Page, hash = "") {
  await page.goto(PATH + hash);
  await page.waitForSelector("[role=tablist]");
}

// The service, type and grouping filters live inside one disclosure per family
// and accept several values at once, so their state is a checkbox rather than a
// pressed pill. Severity stays a row of chips, also multi-valued, with no "All".
function filterBox(page: Page, key: string) {
  return page.locator(`#findings-filters input[type=checkbox][data-key="${key}"]`);
}
function filterTrigger(page: Page, group: string) {
  return page.locator(`#findings-filters details[data-filter-group="${group}"] .ps-filter-trigger-label`);
}
async function openFilterMenu(page: Page, group: string) {
  await page.locator(`#findings-filters details[data-filter-group="${group}"] summary`).click();
}

test("1. dashboard loads with filename in title", async ({ page }) => {
  await loadDashboard(page);
  await expect(page).toHaveTitle(/perf-sentinel: .+\.json/);
});

test("2. keyboard switches tabs via g-prefix shortcut", async ({ page }) => {
  await loadDashboard(page);
  await page.keyboard.press("g");
  await page.keyboard.press("p");
  await expect(page.locator("#tab-pgstat")).toHaveAttribute("aria-selected", "true");
});

test("3. clicking a finding row opens the inline detail pane", async ({ page }) => {
  // Explain lives in the Findings master/detail pane: clicking a row
  // updates the detail in place and the Findings tab stays active (there
  // is no separate Explain tab).
  await loadDashboard(page, "#findings");
  const firstRow = page.locator("#findings-list .ps-row").first();
  await firstRow.click();
  await expect(page.locator("#tab-findings")).toHaveAttribute("aria-selected", "true");
  await expect(page.locator("#explain-content")).toBeVisible();
  const breadcrumb = page.locator("#explain-breadcrumb");
  await expect(breadcrumb).toContainText("trace_id");
});

test("4. clicking a SQL span from the detail tree deep-links into pg_stat", async ({ page }) => {
  await loadDashboard(page, "#findings");
  await page.locator("#findings-list .ps-row").first().click();
  const sqlLink = page.locator(".ps-span-pgstat-link").first();
  if (await sqlLink.count() === 0) {
    test.skip(true, "fixture has no SQL span with a matching pg_stat template");
  }
  await sqlLink.click();
  await expect(page.locator("#tab-pgstat")).toHaveAttribute("aria-selected", "true");
  await expect(page.locator("#pgstat-drill")).toBeVisible();
});

test("5. search filter narrows pg_stat rows", async ({ page }) => {
  await loadDashboard(page, "#pgstat");
  const rowsBefore = await page.locator("#pgstat-body tr").count();
  expect(rowsBefore).toBeGreaterThan(0);
  await page.keyboard.press("/");
  await page.keyboard.type("order_item");
  const visibleAfter = await page
    .locator("#pgstat-body tr")
    .evaluateAll((nodes) => nodes.filter((n) => (n as HTMLElement).style.display !== "none").length);
  expect(visibleAfter).toBeLessThan(rowsBefore);
});

test("6. Export CSV blob carries RFC 4180-escaped content", async ({ page }) => {
  await loadDashboard(page, "#findings");
  // Hook createObjectURL so the export click captures the blob text.
  await page.evaluate(() => {
    const g = globalThis as unknown as { __capturedCsv?: string };
    const originalCreate = URL.createObjectURL.bind(URL);
    URL.createObjectURL = (blob: Blob) => {
      blob.text().then((text) => { g.__capturedCsv = text; });
      return originalCreate(blob);
    };
  });
  await page.locator("#findings-export").click();
  const csv = await page.waitForFunction(() => (globalThis as unknown as { __capturedCsv?: string }).__capturedCsv);
  const body = await csv.jsonValue();
  const text = String(body);
  expect(text.length).toBeGreaterThan(0);

  const lines = text.split(/\r?\n/).filter((l) => l.length > 0);
  const header = lines[0];
  expect(header).toMatch(/^(type|severity|service|trace_id)/i);
  for (const column of [
    "grouping_key", "grouping_value", "grouping_all", "distinct_params",
    "window_ms", "classification_method", "span_duration_us_p50", "span_duration_us_p99",
  ]) {
    expect(header.split(",")).toContain(column);
  }
  expect(text).toContain("prod-eu");
  expect(text).toContain("commerce");
  expect(header.split(",").length).toBeGreaterThan(3);
  expect(lines.length).toBeGreaterThan(1);

  function parseCsvRow(line: string): string[] {
    const cells: string[] = [];
    let cur = "";
    let i = 0;
    let inQuotes = false;
    while (i < line.length) {
      const c = line[i];
      if (inQuotes) {
        if (c === "\"" && line[i + 1] === "\"") {
          cur += "\"";
          i += 2;
        } else if (c === "\"") {
          inQuotes = false;
          i += 1;
        } else {
          cur += c;
          i += 1;
        }
      } else {
        if (c === "\"") {
          inQuotes = true;
          i += 1;
        } else if (c === ",") {
          cells.push(cur);
          cur = "";
          i += 1;
        } else {
          cur += c;
          i += 1;
        }
      }
    }
    cells.push(cur);
    return cells;
  }

  let foundQuotedComma = false;
  for (const line of lines.slice(1)) {
    const parsed = parseCsvRow(line);
    expect(parsed).toHaveLength(header.split(",").length);
    for (const cell of parsed) {
      if (cell.includes(",")) {
        foundQuotedComma = true;
        const quoted = "\"" + cell.replace(/"/g, "\"\"") + "\"";
        expect(line).toContain(quoted);
      }
    }
  }
  expect(
    foundQuotedComma,
    "fixture must carry at least one template with a literal comma so RFC 4180 quoting is exercised"
  ).toBe(true);
});

test("7. hash deep-link applies state on fresh load", async ({ page }) => {
  await loadDashboard(page, "#pgstat&ranking=mean_time&search=order_item");
  await expect(page.locator("#tab-pgstat")).toHaveAttribute("aria-selected", "true");
  const chips = page.locator("#pgstat-rankings .ps-chip");
  await expect(chips.nth(2)).toHaveAttribute("aria-checked", "true");
  // The top-bar box is the only search input and the sole source of truth.
  await expect(page.locator("#topbar-search")).toHaveValue("order_item");
});

test("8. hashchange on in-page update applies state", async ({ page }) => {
  await loadDashboard(page, "#findings");
  await page.evaluate(() => {
    location.hash = "#pgstat&ranking=calls";
  });
  // The assertion below auto-retries until the hashchange handler switches
  // the tab, so no fixed wait is needed.
  await expect(page.locator("#tab-pgstat")).toHaveAttribute("aria-selected", "true");
  const chips = page.locator("#pgstat-rankings .ps-chip");
  await expect(chips.nth(1)).toHaveAttribute("aria-checked", "true");
});

test("9. Copy link button writes location.href to the clipboard", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await loadDashboard(page, "#findings");
  await page.locator("#findings-copy-link").click();
  // The clipboard write is async: wait for it to land, then assert the value.
  await page.waitForFunction(() =>
    navigator.clipboard.readText().then((text) => text.endsWith("#findings"))
  );
  const clip = await page.evaluate(() => navigator.clipboard.readText());
  expect(clip).toMatch(/#findings$/);
});

test("11. j key moves selection and the detail pane follows it", async ({ page }) => {
  // Master/detail: the detail pane is always visible beside the list, so
  // j/k must re-render the detail, not just move the highlight.
  await loadDashboard(page, "#findings");
  await page.waitForSelector("#findings-list .ps-row");
  const rowCount = await page.locator("#findings-list .ps-row").count();
  test.skip(rowCount < 2, "fixture needs at least two findings");
  await page.keyboard.press("j");
  const selectedType = await page
    .locator("#findings-list .ps-row.selected .ps-fin-type")
    .textContent();
  const detailType = await page.locator("#explain-detail-head .ps-detail-h2").textContent();
  expect(detailType?.trim()).toBe(selectedType?.trim());
});

test("12. density defaults to comfort and the toggle persists compact", async ({ page }) => {
  await loadDashboard(page);
  await expect(page.locator("html")).toHaveAttribute("data-density", "comfort");
  // Density and theme sit behind the gear, so the menu opens first.
  await page.locator("#topbar-settings summary").click();
  await page.locator("#density-toggle").click();
  await expect(page.locator("html")).toHaveAttribute("data-density", "compact");
  await page.reload();
  await page.waitForSelector("[role=tablist]");
  await expect(page.locator("html")).toHaveAttribute("data-density", "compact");
});

test("13. clicking a pg_stat header sorts the table and re-click reverses it", async ({ page }) => {
  await loadDashboard(page, "#pgstat");
  const callsHeader = page.locator("#pgstat-table thead th", { hasText: "Calls" });
  const callsColumn = async () =>
    (await page.locator("#pgstat-body tr td:nth-child(2)").allTextContents())
      .map((s) => parseFloat(s.replace(/[^0-9.+-]/g, "")));
  const defaultOrder = await callsColumn();
  expect(defaultOrder.length).toBeGreaterThan(1);
  // The rows must move, not just the header attribute: assert the
  // full column ordering, or a dead applyTableSort would still pass.
  await callsHeader.click();
  await expect(callsHeader).toHaveAttribute("aria-sort", "descending");
  const desc = await callsColumn();
  expect(desc).toEqual([...desc].sort((a, b) => b - a));

  await callsHeader.click();
  await expect(callsHeader).toHaveAttribute("aria-sort", "ascending");
  const asc = await callsColumn();
  expect(asc).toEqual([...asc].sort((a, b) => a - b));
  expect(asc).toEqual([...desc].reverse());

  // Third click restores the report's own order.
  await callsHeader.click();
  await expect(callsHeader).not.toHaveAttribute("aria-sort", /.*/);
  expect(await callsColumn()).toEqual(defaultOrder);
});

test("10. tablist carries ARIA roles and selection state", async ({ page }) => {
  await loadDashboard(page);
  const tablist = page.locator("[role=tablist]");
  await expect(tablist).toHaveCount(1);
  const tabs = page.locator("[role=tablist] [role=tab]");
  const count = await tabs.count();
  expect(count).toBeGreaterThan(0);
  const selectedCount = await page.locator("[role=tab][aria-selected=true]").count();
  expect(selectedCount).toBe(1);
  const falseCount = await page.locator("[role=tab][aria-selected=false]").count();
  expect(selectedCount + falseCount).toBe(count);
});

test("23. Diff and Correlations explain themselves when a search empties them", async ({ page }) => {
  // The query is global, so it can blank a panel the user never typed on.
  // A blank list under a header claiming N items reads as a broken report.
  await page.goto("/dashboard-demo.html#diff");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#tab-diff").count() === 0, "demo fixture has no diff");

  await page.locator("#topbar-search").fill("zzz-matches-nothing");
  for (const id of ["diff-new", "diff-resolved"]) {
    await expect(page.locator(`#${id}-header`), "the header count must follow the search")
      .toContainText("(0)");
    await expect(page.locator(`#${id}-empty`)).toBeVisible();
    await expect(page.locator(`#${id}-empty`)).toContainText("match the current search");
  }

  await page.locator("#tab-correlations").click();
  await expect(page.locator("#correlations-empty")).toBeVisible();
  await expect(page.locator("#correlations-empty")).toContainText("match the current search");

  // Clearing the query restores the rows and hides the empty states again.
  // "/" focuses the box first, which is what Escape's "close search" tier
  // acts on.
  await page.keyboard.press("/");
  await page.keyboard.press("Escape");
  await expect(page.locator("#correlations-empty")).toBeHidden();
  expect(await page.locator("#correlations-list .ps-corr-card").count()).toBeGreaterThan(0);
});

test("19. searching a finding by the type label shown on its row finds it", async ({ page }) => {
  // The findings search matches the data, not the row text, so the blob has to
  // carry the display label ("N+1 SQL") and not just the raw slug
  // ("n_plus_one_sql"), or searching the label a user reads returns nothing.
  await loadDashboard(page, "#findings");
  const label = (await page.locator("#findings-list .ps-fin-type").first().textContent())!.trim();
  expect(label.length).toBeGreaterThan(0);

  await page.locator("#topbar-search").fill(label);
  expect(await page.locator("#findings-list .ps-row").count(),
    `searching the displayed label ${JSON.stringify(label)} must match its own row`)
    .toBeGreaterThan(0);

  // The raw slug still matches, so deep links and scripted queries keep working.
  await page.locator("#topbar-search").fill("n_plus_one");
  expect(await page.locator("#findings-list .ps-row").count()).toBeGreaterThan(0);
});

test("20. a deep link carrying a search leaves findings consistent on any tab", async ({ page }) => {
  // The query is global, so landing on pg_stat still has to rebuild the
  // findings list: a stale list under a filtered badge contradicts itself.
  await loadDashboard(page, "#pgstat&search=order_item");
  const badge = Number(await page.locator("#tab-findings .ps-nav-badge").textContent());
  await page.locator("#tab-findings").click();
  const rows = await page.locator("#findings-list .ps-row").count();
  expect(rows, "the panel must agree with the badge the deep link produced").toBe(badge);
  const counter = await page.locator("#findings-count").textContent();
  expect(counter).toContain(`${badge} findings`);
});

test("21. a slash typed into a text field is not stolen by the search shortcut", async ({ page }) => {
  // "/" focuses the search box, but only when no text field owns the caret.
  // The ack reason is a free-text field and slashes are common in ticket refs.
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  const ackBtn = page.locator("#findings-list .ps-fin-action-btn").first();
  test.skip(await ackBtn.count() === 0, "demo fixture is not in live mode");

  await ackBtn.click();
  await page.locator("#ack-modal-reason").click();
  await page.keyboard.type("see ops/1234");
  await expect(page.locator("#ack-modal-reason")).toHaveValue("see ops/1234");
  expect(await page.evaluate(() => document.activeElement!.id)).toBe("ack-modal-reason");
});

test("22. the Ack button still works after the search re-renders the rows", async ({ page }) => {
  // Typing rebuilds the findings rows, so the per-row Ack listener has to be
  // re-attached. Otherwise live mode locks the user out of acking.
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");

  await page.locator("#topbar-search").fill("s");
  await page.locator("#findings-list .ps-fin-action-btn").first().click();
  await expect(page.locator("#ack-modal")).toBeVisible();
});

test("18. the findings search counts and reaches past the rendered page", async ({ page }) => {
  // dashboard-many.html carries more findings than LIST_CAP (8) renders at
  // once. The search filters the findings data rather than the rendered rows,
  // so the badge must report every match and Show more must reveal matches
  // from later pages. Counting the DOM instead would cap the badge at 8 and
  // search only the first page.
  await page.goto("/dashboard-many.html#findings");
  await page.waitForSelector("[role=tablist]");
  const badge = page.locator("#tab-findings .ps-nav-badge");
  const domRows = () => page.locator("#findings-list .ps-row").count();

  const total = Number(await badge.textContent());
  expect(total, "fixture must exceed LIST_CAP for this test to mean anything")
    .toBeGreaterThan(8);
  expect(await domRows()).toBe(8);

  // Every finding carries "svc" in its service name, so all of them match.
  await page.locator("#topbar-search").fill("svc");
  expect(Number(await badge.textContent()), "badge must not cap at the rendered page")
    .toBe(total);
  expect(await domRows(), "the list stays paginated").toBe(8);

  // Reveal a later page: its rows must be search matches too.
  await page.locator("#findings-show-more").click();
  expect(await domRows()).toBeGreaterThan(8);
  const allMatch = await page.locator("#findings-list .ps-row").evaluateAll(
    (nodes) => nodes.every((n) => n.textContent!.toLowerCase().includes("svc"))
  );
  expect(allMatch, "rows revealed past page 1 must still match the query").toBe(true);

  // A query that matches nothing empties the list and zeroes the badge.
  await page.locator("#topbar-search").fill("zzz-matches-nothing");
  await expect(badge).toHaveText("0");
  expect(await domRows()).toBe(0);
});

test("14. the top-bar box is the only search input on every tab", async ({ page }) => {
  // Guards against reintroducing a per-panel search input beside the
  // top-bar one, which would show two search bars.
  await loadDashboard(page);
  for (const tab of ["findings", "pgstat", "mysqlstat", "diff", "correlations"]) {
    // The panels are static template markup, but a tab is only registered
    // when the payload carries its data, so gate on the nav button.
    if (await page.locator(`#tab-${tab}`).count() === 0) continue;
    await page.locator(`#tab-${tab}`).click();
    await expect(page.locator(`#panel-${tab} input[type=search]`)).toHaveCount(0);
  }
  const visibleSearches = page.locator("input[type=search]:visible");
  await expect(visibleSearches).toHaveCount(1);
  await expect(visibleSearches).toHaveAttribute("id", "topbar-search");
});

test("15. search from a non-searchable tab reports matches in the nav badges", async ({ page }) => {
  // Typing from Overview gets its feedback from the nav badge, so the count
  // must react without leaving the tab.
  await loadDashboard(page, "#overview");
  const badge = page.locator("#tab-findings .ps-nav-badge");
  const total = Number(await badge.textContent());
  expect(total).toBeGreaterThan(0);

  await page.locator("#topbar-search").fill("zzz-matches-nothing");
  await expect(badge).toHaveText("0");

  // Escape clears the query and restores the registered total.
  await page.keyboard.press("Escape");
  await expect(badge).toHaveText(String(total));
});

test("16. the search survives a tab switch and marks the revealed panel", async ({ page }) => {
  await loadDashboard(page, "#pgstat");
  await page.locator("#topbar-search").fill("order_item");
  const visibleOnPgstat = await page
    .locator("#pgstat-body tr")
    .evaluateAll((nodes) => nodes.filter((n) => (n as HTMLElement).style.display !== "none").length);
  expect(visibleOnPgstat).toBeGreaterThan(0);

  // Leave and come back: the query must not be wiped by the switch.
  await page.locator("#tab-findings").click();
  await page.locator("#tab-pgstat").click();
  await expect(page.locator("#topbar-search")).toHaveValue("order_item");
  const visibleAfter = await page
    .locator("#pgstat-body tr")
    .evaluateAll((nodes) => nodes.filter((n) => (n as HTMLElement).style.display !== "none").length);
  expect(visibleAfter).toBe(visibleOnPgstat);
  // Marks are applied lazily, only to the panel on screen.
  expect(await page.locator("#pgstat-body mark.ps-mark").count()).toBeGreaterThan(0);
});

test("17. pg_stat actions stay grouped and right-aligned at every width", async ({ page }) => {
  // Layout guard without screenshots. The auto margin that pushes the actions
  // right must sit on a wrapper around both buttons, not on one button: the
  // controls row wraps below 920px, and a margin on the export button alone
  // would leave the copy link stranded on the next line, left-aligned. Only
  // the narrow viewport catches this. A default-width check passes either way.
  for (const width of [1440, 1024, 780]) {
    await page.setViewportSize({ width, height: 900 });
    await loadDashboard(page, "#pgstat");
    // Measure the buttons themselves rather than their wrapper, so this
    // asserts the visible outcome and not the mechanism that achieves it.
    const controls = await page.locator("#panel-pgstat .ps-pgstat-controls").boundingBox();
    const exportBox = await page.locator("#pgstat-export").boundingBox();
    const copyBox = await page.locator("#pgstat-copy-link").boundingBox();
    expect(controls, `controls row missing at ${width}px`).not.toBeNull();

    expect(Math.abs(exportBox!.y - copyBox!.y), `buttons split across lines at ${width}px`)
      .toBeLessThan(2);
    const rightmost = Math.max(exportBox!.x + exportBox!.width, copyBox!.x + copyBox!.width);
    const gap = (controls!.x + controls!.width) - rightmost;
    expect(Math.abs(gap), `buttons not right-aligned at ${width}px`).toBeLessThan(2);
  }
});

test("24. each side of a correlation opens its own finding", async ({ page }) => {
  // The card is split in two click zones: the source side opens the
  // triggering finding, the target side the triggered one. The detail must
  // never read "undefined", and the tree must light a span.
  await page.goto("/dashboard-demo.html#correlations");
  await page.waitForSelector("[role=tablist]");
  await expect(page.locator("#correlations-list")).toContainText("k8s.namespace.name=prod-eu");
  await expect(page.locator("#correlations-list")).toContainText("service.namespace=finance");
  const zones = page.locator("#correlations-list .ps-corr-side-link");
  const zoneCount = await zones.count();
  expect(zoneCount, "the demo fixture must carry clickable correlation sides")
    .toBeGreaterThan(0);
  // Per card, not in aggregate: a source side that resolves nothing is rendered
  // inert and silent, so a dead left half would go unnoticed.
  const cards = await page.locator("#correlations-list .ps-corr-card").count();
  expect(zoneCount, "both sides of every card must be live").toBe(cards * 2);
  await zones.first().click();
  const h2 = page.locator("#explain-detail-head .ps-detail-h2");
  await expect(h2).toBeVisible();
  await expect(h2).not.toHaveText(/undefined/i);
  await expect(h2).not.toHaveText("");
  // The detail describes the target-side finding whose trace this is, so its
  // offending span is present and highlighted in the tree.
  expect(await page.locator("#explain-tree .hilite").count()).toBeGreaterThan(0);
});

test("24b. the correlations CSV carries both sample traces", async ({ page }) => {
  await page.goto("/dashboard-demo.html#correlations");
  await page.waitForSelector("[role=tablist]");
  await page.evaluate(() => {
    const g = globalThis as unknown as { __capturedCsv?: string };
    const originalCreate = URL.createObjectURL.bind(URL);
    URL.createObjectURL = (blob: Blob) => {
      blob.text().then((text) => { g.__capturedCsv = text; });
      return originalCreate(blob);
    };
  });
  await page.locator("#correlations-export").click();
  const csv = await page.waitForFunction(() => (globalThis as unknown as { __capturedCsv?: string }).__capturedCsv);
  const lines = String(await csv.jsonValue()).split(/\r?\n/).filter((l) => l.length > 0);
  const header = lines[0].split(",");
  const src = header.indexOf("source_sample_trace_id");
  expect(src, "source column present").toBeGreaterThan(-1);
  expect(header[src + 1]).toBe("sample_trace_id");
  expect(lines.some((l) => l.includes(",trace-order-01,trace-chat-05,"))).toBe(true);
  const q = header.indexOf("q_value");
  expect(q, "q_value column present").toBeGreaterThan(-1);
  // Appended at the end, so the existing columns keep their positions.
  expect(header.slice(src))
    .toEqual(["source_sample_trace_id", "sample_trace_id",
      "expected_co_occurrences", "lift", "p_value", "q_value", "approximate"]);
  // The tested pair carries its q-value, the older one leaves the cell empty.
  const tested = lines.find((l) => l.includes(",trace-order-01,trace-chat-05,"))!.split(",");
  expect(tested[q]).toBe("4.2e-12");
  expect(lines.slice(1).filter((l) => l.split(",")[q] === "")).toHaveLength(1);
});

test("24c. a correlation card shows lift and q-value, an older one shows neither", async ({ page }) => {
  await page.goto("/dashboard-demo.html#correlations");
  await page.waitForSelector("[role=tablist]");
  const metas = page.locator("#correlations-list .ps-corr-meta");
  await expect(metas).toHaveCount(3);
  // Sorted by q ascending within a severity rank: the tested pairs lead.
  await expect(metas.nth(0)).toContainText("lift ");
  await expect(metas.nth(0)).toContainText(" · q ");
  const all = await metas.allTextContents();
  expect(all).toContain("lift 2.8 · q <0.001 · trigger 88% · lag 38 ms · 42 traces");
  expect(all).toContain("lift 2.5 · q 0.004 · trigger 86% · lag 12 ms · 19 traces");
  // The card relayed from an older daemon keeps the trigger rate alone.
  expect(all).toContain("conf 57% · lag 98 ms · 8 traces");
  expect(all.join(" ")).not.toMatch(/undefined|NaN/);
});

test("25. a hash naming an absent service does not silently empty the list", async ({ page }) => {
  // severity is validated against the three known values, and service must be
  // validated the same way, or a stale/hand-edited hash filters to nothing with no
  // active chip to explain the empty list.
  await loadDashboard(page, "#findings&service=ghost-svc-does-not-exist");
  expect(await page.locator("#findings-list .ps-row").count(),
    "an unknown service must be ignored, not applied").toBeGreaterThan(0);
  await expect(page.locator("#findings-filters input[type=checkbox]:checked"),
    "an ignored value must leave no box ticked").toHaveCount(0);
  await expect(filterTrigger(page, "svc"), "and the menu must read as idle").toHaveText("Service");
  await expect(page.locator("#findings-filters .ps-chip.active"),
    "an ignored value must leave no chip pressed").toHaveCount(0);

  // A real service from the data still applies.
  await loadDashboard(page, "#findings&service=order-svc");
  await expect(filterBox(page, "svc:order-svc")).toBeChecked();
  await expect(filterTrigger(page, "svc")).toHaveText("Service · 1");
});

test("25b. several values in one family are OR'd, and the families AND together", async ({ page }) => {
  await loadDashboard(page, "#findings");
  const all = await page.locator("#findings-list .ps-row").count();

  await loadDashboard(page, "#findings&type=n_plus_one_sql");
  const oneType = await page.locator("#findings-list .ps-row").count();
  await loadDashboard(page, "#findings&type=n_plus_one_sql,redundant_sql");
  const twoTypes = await page.locator("#findings-list .ps-row").count();
  await expect(filterTrigger(page, "type")).toHaveText("Type · 2");
  expect(twoTypes, "a second type widens the list").toBeGreaterThan(oneType);
  expect(twoTypes, "but never past the unfiltered set").toBeLessThanOrEqual(all);

  // Adding a family narrows, because groups AND with each other.
  await loadDashboard(page, "#findings&type=n_plus_one_sql,redundant_sql&service=order-svc");
  const narrowed = await page.locator("#findings-list .ps-row").count();
  expect(narrowed, "a service on top narrows the same set").toBeLessThanOrEqual(twoTypes);
});

/// "1 findings" for a count of one looks like a broken template
/// rather than a number.
test("25e. counters agree with their own noun at one", async ({ page }) => {
  const counter = page.locator("#findings-count");
  await loadDashboard(page, "#findings");
  await expect(counter).toContainText(/^\d+ findings/, { timeout: 5000 });

  // Narrow to a single row: severity and service together leave one.
  await loadDashboard(page, "#findings&severity=warning&service=notify-svc");
  const rows = await page.locator("#findings-list .ps-row").count();
  expect(rows, "this fixture must narrow to exactly one row").toBe(1);
  await expect(counter).toHaveText("1 finding · 1 shown");
});

test("25c. severity chips stack instead of replacing each other", async ({ page }) => {
  // The chips are not a radiogroup: a second click widens the selection
  // instead of moving it, and there is no "All" chip.
  const sevChip = (key: string) => page.locator(`#findings-filters .ps-chip[data-key="sev:${key}"]`);
  const shownSeverities = async () =>
    new Set(await page.locator("#findings-list .ps-row .ps-sev").evaluateAll(
      (nodes) => nodes.map((n) => (n as HTMLElement).dataset.sev)));

  // This fixture holds warnings and infos, no critical, so only two chips exist.
  await loadDashboard(page, "#findings");
  await expect(page.locator('#findings-filters .ps-chip[data-key="all"]'),
    "the All chip is gone: no selection already means no restriction").toHaveCount(0);

  await sevChip("warning").click();
  await expect(sevChip("warning")).toHaveAttribute("aria-pressed", "true");
  expect(await shownSeverities()).toEqual(new Set(["warn"]));

  await sevChip("info").click();
  expect(await shownSeverities(), "the second chip adds, it does not replace")
    .toEqual(new Set(["warn", "info"]));
  await expect(page).toHaveURL(/severity=warning,info/);

  // The hash restores both, and re-clicking one drops only that one.
  await loadDashboard(page, "#findings&severity=warning,info");
  await expect(sevChip("warning")).toHaveAttribute("aria-pressed", "true");
  await expect(sevChip("info")).toHaveAttribute("aria-pressed", "true");
  await sevChip("warning").click();
  expect(await shownSeverities()).toEqual(new Set(["info"]));

  // A pre-multi-select link carrying one value still applies.
  await loadDashboard(page, "#findings&severity=warning");
  await expect(sevChip("warning")).toHaveAttribute("aria-pressed", "true");
  expect(await shownSeverities()).toEqual(new Set(["warn"]));
});

test("25d. the clear button empties every family in one click", async ({ page }) => {
  // Escape does this too. With no "All" chip, a pointer user would otherwise
  // un-press each pill and untick each box one by one.
  const clear = page.locator("#findings-clear");
  await loadDashboard(page, "#findings");
  await expect(clear, "nothing to clear, so no button").toBeHidden();
  await expect(clear, "an action, not a toggle").not.toHaveAttribute("aria-pressed", /.*/);

  // Two families at once: a severity pill and a service box.
  await loadDashboard(page, "#findings&severity=warning&service=order-svc");
  await expect(clear).toBeVisible();
  await clear.click();

  await expect(clear, "it hides itself once the row is empty").toBeHidden();
  await expect(page.locator("#findings-filters .ps-chip[aria-pressed=true]")).toHaveCount(0);
  await expect(page.locator("#findings-filters input[type=checkbox]:checked")).toHaveCount(0);
  await expect(filterTrigger(page, "svc"), "the menu reads as idle again").toHaveText("Service");
  await expect(page, "and the URL follows").toHaveURL(/#findings$/);
});

test("26. type and effective grouping filters combine and expose ARIA state", async ({ page }) => {
  await loadDashboard(page, `#findings&grouping=${encodeURIComponent(K8S_PROD_EU)}&type=n_plus_one_sql`);

  // This fixture groups some findings by k8s.namespace.name and others by
  // service.namespace, so the menu keeps its generic name and every option
  // keeps its own key. Dropping the key here would file "finance" under a
  // header reading "k8s.namespace.name".
  await expect(filterTrigger(page, "group")).toHaveText("Grouping · 1");
  await openFilterMenu(page, "group");
  await expect(page.locator(`#findings-filters details[data-filter-group="group"] label`)
    .filter({ hasText: "k8s.namespace.name=prod-eu" })).toHaveCount(1);
  await expect(page.locator(`#findings-filters details[data-filter-group="group"] label`)
    .filter({ hasText: "service.namespace=finance" })).toHaveCount(1);
  await expect(filterBox(page, `group:${K8S_PROD_EU}`)).toBeChecked();
  await expect(filterBox(page, "type:n_plus_one_sql")).toBeChecked();
  expect(await page.locator("#findings-list .ps-row").count()).toBeGreaterThan(0);
  const labels = await page.locator("#findings-list .ps-fin-type").allTextContents();
  expect(labels.every((label) => label.trim() === "N+1 SQL")).toBe(true);
});

test("27. the second grouping attribute is the fallback when the first is absent", async ({ page }) => {
  await loadDashboard(page, `#findings&grouping=${encodeURIComponent(SERVICE_FINANCE)}`);

  await expect(filterBox(page, `group:${SERVICE_FINANCE}`)).toBeChecked();
  expect(await page.locator("#findings-list .ps-row").count()).toBeGreaterThan(0);

  await page.evaluate(() => { location.hash = "#findings&grouping=ghost"; });
  await expect(filterBox(page, `group:${SERVICE_FINANCE}`)).not.toBeChecked();
  expect(await page.locator("#findings-list .ps-row").count()).toBeGreaterThan(0);

  await loadDashboard(page, "#findings&service=chat-svc");
  expect(await page.locator("#findings-list .ps-row").count()).toBeGreaterThan(0);
  await expect(page.locator('#findings-filters input[data-key="group:"]')).toHaveCount(0);
  await page.locator("#findings-list .ps-row").first().click();
  await expect(page.locator("#explain-detail-head .ps-meta-grid"))
    .not.toContainText(/service\.namespace|k8s\.namespace\.name/);
});

test("28. finding detail shows evidence and expands highlighted occurrences", async ({ page }) => {
  await loadDashboard(page, `#findings&type=n_plus_one_sql&grouping=${encodeURIComponent(K8S_PROD_EU)}`);
  await page.locator("#findings-list .ps-row").first().click();

  const detail = page.locator("#explain-detail-head");
  await expect(detail).toContainText("service.namespace");
  await expect(detail).toContainText("commerce");
  await expect(detail).toContainText("k8s.namespace.name");
  await expect(detail).toContainText("prod-eu");
  await expect(detail).toContainText("distinct params");
  await expect(detail).toContainText("classification");
  await expect(detail).toContainText("direct");

  const highlighted = page.locator("#explain-tree .ps-span.hilite");
  expect(await highlighted.count()).toBeGreaterThan(1);
  await expect(highlighted.first().locator(".ps-span-time")).not.toHaveText("");
});

test("29. grouping filters and occurrence evidence fit a narrow viewport", async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 900 });
  await loadDashboard(page, `#findings&type=n_plus_one_sql&grouping=${encodeURIComponent(K8S_PROD_EU)}`);
  await page.locator("#findings-list .ps-row").first().click();

  const overflow = await page.evaluate(() =>
    document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow, "the filters and evidence must not widen the page").toBeLessThanOrEqual(1);
  await expect(filterBox(page, `group:${K8S_PROD_EU}`)).toBeChecked();
  await expect(page.locator("#explain-tree .ps-span.hilite .ps-span-time").first()).toBeVisible();
});

test("29b. a long query in the trace tree scrolls inside its own row", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await loadDashboard(page, "#findings");
  await page.locator("#findings-list .ps-row").first().click();
  await expect(page.locator("#explain-tree .ps-span").nth(1)).toBeVisible();

  const layout = await page.evaluate(() => {
    const tree = document.getElementById("explain-tree")!;
    const texts = Array.from(tree.querySelectorAll<HTMLElement>(".ps-span-text"));
    const long = texts[0];
    long.textContent = "SELECT " + Array.from({ length: 40 }, (_, i) => `t.column_${i}`).join(", ")
      + " FROM very_long_table_name t WHERE t.id = ?";
    const row = long.closest<HTMLElement>(".ps-span")!;
    const duration = row.querySelector<HTMLElement>(".ps-span-dur")!;
    long.scrollLeft = long.scrollWidth;
    const de = document.documentElement;
    return {
      rowScrolls: long.scrollWidth > long.clientWidth && getComputedStyle(long).overflowX === "auto",
      reachedEnd: long.scrollLeft > 0,
      othersStill: texts.slice(1).every((text) => text.scrollLeft === 0),
      durationInRow: duration.getBoundingClientRect().right <= row.getBoundingClientRect().right + 1,
      treeScrolls: tree.scrollWidth > tree.clientWidth,
      pageOverflow: de.scrollWidth - de.clientWidth,
    };
  });

  expect(layout.rowScrolls, "the long row must offer its own horizontal scroll").toBe(true);
  expect(layout.reachedEnd, "the end of the query must be reachable").toBe(true);
  expect(layout.othersStill, "scrolling one row leaves the others in place").toBe(true);
  expect(layout.durationInRow, "the duration stays visible beside the query").toBe(true);
  expect(layout.treeScrolls, "the tree itself does not scroll").toBe(false);
  expect(layout.pageOverflow, "the page does not widen").toBeLessThanOrEqual(1);
});

test("30. occurrence timestamps accept short fractional seconds", async ({ page }) => {
  await loadDashboard(page, `#findings&type=n_plus_one_sql&grouping=${encodeURIComponent(K8S_PROD_EU)}`);
  await page.locator("#findings-list .ps-row").first().click();

  // 10:00:00.01Z in Europe/Paris, the zone pinned in playwright.config.ts.
  await expect(page.locator("#explain-tree .ps-span.hilite .ps-span-time").first())
    .toHaveText("12:00:00.01");
});

test("30b. the finding footer dates a window that crosses local midnight", async ({ page }) => {
  // Same UTC day, but 23:59 and 00:01 in Paris: the dates must show.
  await page.route("**/dashboard.html", async (route) => {
    const response = await route.fetch();
    const body = (await response.text())
      .replace(/"first_timestamp":"[^"]*"/g, '"first_timestamp":"2026-04-20T21:59:00Z"')
      .replace(/"last_timestamp":"[^"]*"/g, '"last_timestamp":"2026-04-20T22:01:00Z"');
    await route.fulfill({ response, body });
  });
  await loadDashboard(page, `#findings&type=n_plus_one_sql&grouping=${encodeURIComponent(K8S_PROD_EU)}`);
  await page.locator("#findings-list .ps-row").first().click();

  await expect(page.locator("#explain-foot"))
    .toContainText("seen first 2026-04-20 23:59:00 · last 2026-04-21 00:01:00");
});

test("31. HTTP N+1 help describes heuristic and forced classification", async ({ page }) => {
  await loadDashboard(page, `#findings&type=n_plus_one_http&grouping=${encodeURIComponent(K8S_PROD_EU)}`);
  await page.locator("#findings-list .ps-row").first().click();

  const help = await page.locator("#explain-detail-head .ps-nav-help").getAttribute("aria-label");
  expect(help).toContain("timing and trace-shape signals");
  expect(help).toContain("always mode deliberately forces that classification without those signals");
  expect(help).not.toContain("instrumentation has already collapsed parameters");
});

test("32. redundant evidence excludes the same template with other parameters", async ({ page }) => {
  await loadDashboard(page, `#findings&type=redundant_sql&grouping=${encodeURIComponent(SERVICE_FINANCE)}`);
  await page.locator("#findings-list .ps-row").first().click();

  await expect(page.locator("#explain-detail-head")).toContainText("×4");
  await expect(page.locator("#explain-tree .ps-span.hilite")).toHaveCount(4);
});

test("33. slow evidence excludes fast context and reports omitted traces", async ({ page }) => {
  await loadDashboard(page, "#findings&type=slow_http");
  await page.locator("#findings-list .ps-row").first().click();

  await expect(page.locator("#explain-detail-head")).toContainText("×8");
  await expect(page.locator("#explain-tree .ps-span.hilite")).toHaveCount(1);
  await expect(page.locator("#explain-evidence-note"))
    .toHaveText("Showing 1 of 8 offending occurrences from the representative trace.");
});

test("34. legacy approximate evidence remains grouped", async ({ page }) => {
  await page.route("**/dashboard.html", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const withoutExactIds = body.replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        payload.culprit_spans = null;
        return open + JSON.stringify(payload) + close;
      },
    );
    await route.fulfill({ response, body: withoutExactIds });
  });
  await loadDashboard(page, `#findings&type=n_plus_one_sql&grouping=${encodeURIComponent(K8S_PROD_EU)}`);
  await page.locator("#findings-list .ps-row").first().click();

  await expect(page.locator("#explain-tree .ps-span.hilite")).toHaveCount(1);
  await expect(page.locator("#explain-tree .ps-span.hilite .ps-span-count")).toContainText("×");
});

test("35. evidence note reports occurrences omitted by the DOM cap", async ({ page }) => {
  await page.route("**/dashboard.html", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const cappedEvidence = body.replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        const finding = payload.report.findings.find((candidate: Record<string, any>) =>
          (candidate.type || candidate.finding_type) === "n_plus_one_sql" &&
          (candidate.grouping || [])[0]?.value === "prod-eu");
        const trace = payload.embedded_traces.find(
          (candidate: Record<string, any>) => candidate.trace_id === finding.trace_id);
        finding.pattern.occurrences = 2001;
        trace.spans = Array.from({ length: 2001 }, (_, i) => ({
          span_id: `cap-${i}`,
          timestamp: "2026-04-20T10:00:00.000Z",
          service: finding.service,
          endpoint: finding.source_endpoint,
          event_type: "sql",
          operation: "SELECT",
          template: finding.pattern.template,
          duration_us: 1,
        }));
        // Same key the sink builds: grouping key and value are both
        // length-prefixed in UTF-8 bytes.
        const grouping = (finding.grouping || [])[0];
        const encoder = new TextEncoder();
        const key = [
          finding.trace_id,
          finding.signature,
          finding.first_timestamp || "",
          finding.last_timestamp || "",
          `${encoder.encode(grouping.key).length}:${grouping.key}`,
          `${encoder.encode(grouping.value).length}:${grouping.value}`,
        ].join("|");
        payload.culprit_spans = { [key]: trace.spans.map((span: Record<string, any>) => span.span_id) };
        return open + JSON.stringify(payload) + close;
      },
    );
    await route.fulfill({ response, body: cappedEvidence });
  });
  await loadDashboard(page, `#findings&type=n_plus_one_sql&grouping=${encodeURIComponent(K8S_PROD_EU)}`);
  await page.locator("#findings-list .ps-row").first().click();

  await expect(page.locator("#explain-tree .ps-span.hilite")).toHaveCount(2000);
  await expect(page.locator("#explain-evidence-note"))
    .toHaveText("Showing 2000 of 2001 offending occurrences from the representative trace.");
});

test("28. the sort control does not masquerade as an applied filter", async ({ page }) => {
  // `.active` marks an applied filter. The sort chips share `.ps-chip` for the
  // look, so giving them `.active` too would make every "which filter is on"
  // selector ambiguous and break test 25. Sort also lives in the panel toolbar
  // rather than among the filters, which is the structural half of the same
  // guarantee.
  await loadDashboard(page, "#findings");
  await expect(page.locator("#findings-sort [data-sort-key]"),
    "sort belongs to the toolbar, not to the filter row").toHaveCount(2);
  await expect(page.locator("#findings-filters [data-sort-key]")).toHaveCount(0);
  expect(await page.locator("#findings-filters .ps-chip.active").count(),
    "with no filter applied no chip is active").toBe(0);
  await page.locator('[data-sort-key="impact"]').click();
  expect(await page.locator("#findings-filters .ps-chip.active").count(),
    "switching the sort must not mark a filter as applied").toBe(0);
  expect(await page.locator('[data-sort-key="impact"].ps-sort-on').count(),
    "the active sort carries its own marker").toBe(1);
});

test("28b. a filter menu closes on Escape without clearing the filters", async ({ page }) => {
  // A <details> is neither a dialog nor a text field, so without its own tier in
  // the Escape ladder the keydown would fall through to "clear the filter
  // chips" and wipe a selection the user only meant to stop editing.
  await loadDashboard(page, "#findings&service=order-svc");
  await openFilterMenu(page, "svc");
  await expect(page.locator('#findings-filters details[data-filter-group="svc"]'))
    .toHaveAttribute("open", "");
  await page.keyboard.press("Escape");
  await expect(page.locator('#findings-filters details[data-filter-group="svc"]'))
    .not.toHaveAttribute("open", "");
  await expect(filterBox(page, "svc:order-svc"), "the selection must survive").toBeChecked();
});

test("28c. Escape in the search box clears the query, menu open or not", async ({ page }) => {
  // Cmd+K moves focus into the search without any pointer event, so a menu
  // opened by keyboard is still open behind it. Escape typed in a field belongs
  // to that field: the menu tier must not intercept it and bounce focus back to
  // the trigger with the query left in place.
  await loadDashboard(page, "#findings");
  await openFilterMenu(page, "svc");
  await page.keyboard.press("ControlOrMeta+k");
  await page.keyboard.type("order");
  await expect(page.locator("#topbar-search")).toHaveValue("order");
  await page.keyboard.press("Escape");
  await expect(page.locator("#topbar-search"), "the field owns this Escape").toHaveValue("");
  // closeSearch blurs the field, so the assertion is where focus did not go:
  // the menu trigger, which is where the disclosure tier would have sent it.
  await expect(page.locator('#findings-filters details[data-filter-group="svc"] summary'))
    .not.toBeFocused();
});

test("26. wide tables scroll inside their card instead of being clipped", async ({ page }) => {
  // .ps-card clips with overflow:hidden. A table wider than the card (the acks
  // signatures at a narrow width) must scroll in place, and the page body must
  // never scroll horizontally.
  await page.setViewportSize({ width: 760, height: 900 });
  await page.goto("/dashboard-demo.html#acknowledgments");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#acks-table").count() === 0, "demo fixture is not in live mode");

  const state = await page.evaluate(() => {
    const card = document.getElementById("acks-table")!.closest(".ps-card") as HTMLElement;
    const de = document.documentElement;
    return {
      overflowX: getComputedStyle(card).overflowX,
      scrollable: card.scrollWidth > card.clientWidth,
      // documentElement, not body: body.clientWidth is skewed by the vertical
      // scrollbar and gives a false positive.
      docHOverflow: de.scrollWidth - de.clientWidth,
    };
  });
  expect(state.overflowX).toBe("auto");
  expect(state.scrollable, "the card must actually be scrollable when the table overflows").toBe(true);
  expect(state.docHOverflow, "the page must never scroll horizontally").toBeLessThanOrEqual(1);
});

test("27. the live-mode topbar wraps instead of overflowing on a narrow viewport", async ({ page }) => {
  // Live mode packs the most into the topbar (status, Refresh, density, theme).
  // Below ~760px those must wrap to a second line, not push the page into a
  // horizontal scroll.
  await page.setViewportSize({ width: 720, height: 900 });
  await page.goto("/dashboard-demo.html#overview");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#ps-daemon-status").isVisible() === false, "not live mode");
  const overflow = await page.evaluate(() =>
    document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow, "topbar must wrap, the page must not scroll horizontally").toBeLessThanOrEqual(1);
});

test("36. the ack modal names every grouping the acknowledgment will cover", async ({ page }) => {
  // An ack is keyed on the signature alone, so it silences every row that
  // shares it. The list shows one row per grouping, so the modal must say
  // so before the operator confirms.
  await page.route("**/dashboard-demo.html", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const shared = body.replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        // Every finding shares the signature, so whichever row sorts first
        // is the one under test, and the two distinct grouping values make
        // the expected count deterministic.
        payload.report.findings.forEach((f: Record<string, any>, i: number) => {
          f.signature = "shared-sig";
          f.grouping = [{ key: "tenant.id", value: i % 2 === 0 ? "acme" : "globex" }];
        });
        return open + JSON.stringify(payload) + close;
      },
    );
    await route.fulfill({ response, body: shared });
  });
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");

  await page.locator("#findings-list .ps-fin-action-btn").first().click();
  const scope = page.locator("#ack-modal-scope");
  await expect(scope).toBeVisible();
  await expect(scope).toContainText("2 groupings");
  await expect(scope).toContainText("tenant.id");
  await expect(scope).toContainText("acme");
  await expect(scope).toContainText("globex");
});

test("37. report warnings render in a banner that survives a tab switch", async ({ page }) => {
  // A run-level warning ("these numbers are estimates") stays true on every
  // tab, so the banner lives outside the panels.
  await loadDashboard(page);
  await expect(page.locator("#report-warnings")).toBeHidden();

  await page.route("**/dashboard.html", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const patched = body.replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        payload.report.warning_details = [
          { kind: "tuning", message: "[green.alumet] configured but this is a batch run" },
        ];
        return open + JSON.stringify(payload) + close;
      },
    );
    await route.fulfill({ response, body: patched });
  });
  await page.reload();
  await page.waitForSelector("[role=tablist]");

  const banner = page.locator("#report-warnings");
  await expect(banner).toContainText("tuning");
  await expect(banner).toContainText("[green.alumet] configured");
  // A tuning hint reports nothing broken, so it must not borrow the warn tone.
  await expect(banner).toHaveAttribute("data-tone", "info");

  // Switch tabs: the banner stays visible.
  await page.keyboard.press("g");
  await page.keyboard.press("p");
  await expect(page.locator("#tab-pgstat")).toHaveAttribute("aria-selected", "true");
  await expect(banner).toBeVisible();
});

test("38. the ack modal distinguishes equal grouping values from different keys", async ({ page }) => {
  await page.route("**/dashboard-demo.html", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const shared = body.replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        payload.report.findings.forEach((f: Record<string, any>, i: number) => {
          f.signature = "same-value-sig";
          f.grouping = [{
            key: i % 2 === 0 ? "tenant.id" : "k8s.namespace.name",
            value: "prod",
          }];
        });
        return open + JSON.stringify(payload) + close;
      },
    );
    await route.fulfill({ response, body: shared });
  });
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");

  await page.locator("#findings-list .ps-fin-action-btn").first().click();
  const scope = page.locator("#ack-modal-scope");
  await expect(scope).toBeVisible();
  await expect(scope).toContainText("2 groupings");
  await expect(scope).toContainText("tenant.id=prod");
  await expect(scope).toContainText("k8s.namespace.name=prod");
});

test("39. the ack modal warns when a signature spans grouped and ungrouped rows", async ({ page }) => {
  // The silent case: one grouped row and one ungrouped row share a signature,
  // so acking either silences both while only one label exists to list.
  await page.route("**/dashboard-demo.html", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const shared = body.replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        payload.report.findings.forEach((f: Record<string, any>, i: number) => {
          f.signature = "shared-sig";
          f.grouping = i % 2 === 0 ? [{ key: "tenant.id", value: "acme" }] : [];
        });
        return open + JSON.stringify(payload) + close;
      },
    );
    await route.fulfill({ response, body: shared });
  });
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");

  await page.locator("#findings-list .ps-fin-action-btn").first().click();
  const scope = page.locator("#ack-modal-scope");
  await expect(scope).toBeVisible();
  await expect(scope).toContainText("tenant.id");
  await expect(scope).toContainText("no grouping");
});

test("40. long SQL templates wrap instead of scrolling the pg_stat table sideways", async ({ page }) => {
  // A pg_stat template is a full statement, routinely past 100 characters
  // and often a comma-separated column list with no space to break at.
  // Without a wrap rule the cell sets the table's minimum width and pushes
  // the figures out of the card, which then scrolls horizontally.
  await page.setViewportSize({ width: 900, height: 800 });
  await loadDashboard(page, "#pgstat");
  await expect(page.locator("#pgstat-body tr").first()).toBeVisible();

  // The committed CSV has no statement long enough to overflow, so the
  // assertion would hold with or without the wrap rule.
  // Plant the real shape instead: a 200-char column list with no space in
  // it, which only `overflow-wrap: anywhere` can shrink below its own
  // width. `break-word` leaves the intrinsic minimum intact and overflows.
  const overflow = await page.locator("#pgstat-table").evaluate((table) => {
    const td = table.querySelector("#pgstat-body td.ps-pg-template") as HTMLElement;
    const cols = Array.from({ length: 20 }, (_, i) => `order_item_column_${i}`);
    td.textContent = `SELECT ${cols.join(",")} FROM order_item WHERE order_id = $1`;
    const card = (table as HTMLElement).closest(".ps-card") as HTMLElement;
    return card.scrollWidth - card.clientWidth;
  });
  expect(overflow).toBe(0);

  // mysql_stat labels its template cell with the same class and is off in
  // this fixture, so assert the rule rather than the rendered table: only
  // `anywhere` shrinks the intrinsic minimum width, `break-word` does not.
  const wrap = await page.locator("#pgstat-body td.ps-pg-template").first()
    .evaluate((td) => getComputedStyle(td as HTMLElement).overflowWrap);
  expect(wrap).toBe("anywhere");
});

test("41. a long endpoint wraps in its meta card instead of ellipsizing", async ({ page }) => {
  // The card is the one place the endpoint is read in full, and a value cut
  // at "..." can be neither read nor selected. The grid tracks sit near
  // 150px, so a real route template runs out of room immediately.
  await page.setViewportSize({ width: 1440, height: 900 });
  await loadDashboard(page, "#findings");
  await page.locator("#findings-list .ps-row").first().click();
  const value = page.locator("#explain-detail-head .ps-meta-cell-value.mono").first();
  await expect(value).toBeVisible();

  // The demo dataset has no route long enough to trigger it, so plant one.
  const overflow = await value.evaluate((el) => {
    el.textContent =
      "GET /api/v2/commerce/checkout/cart/{cartId}/items/{itemId}/enrichment/details/expanded";
    const cell = (el as HTMLElement).closest(".ps-meta-cell") as HTMLElement;
    return cell.scrollWidth - cell.clientWidth;
  });
  expect(overflow).toBe(0);

  // The card grows in height rather than clipping: nowrap would force the
  // ellipsis, and the parent's overflow-wrap does the breaking.
  const style = await value.evaluate((el) => {
    const cs = getComputedStyle(el as HTMLElement);
    return { whiteSpace: cs.whiteSpace, textOverflow: cs.textOverflow, overflowWrap: cs.overflowWrap };
  });
  expect(style.whiteSpace).toBe("normal");
  expect(style.textOverflow).toBe("clip");
  expect(style.overflowWrap).toBe("anywhere");
});

test("42. rows that ellipsize carry their full value on the title", async ({ page }) => {
  // A dense row keeps its single line, so the tooltip is the only way back to
  // the whole value. This test covers the gate rule and the diff row. The
  // findings row and the span row carry the title too.
  await loadDashboard(page, "#overview");
  const ruleName = page.locator(".ps-hero-rule-name").first();
  await expect(ruleName).toBeVisible();
  expect(await ruleName.getAttribute("title")).toBe(
    (await ruleName.textContent())?.trim()
  );

  // This fixture carries no diff payload, so the tab does not render and the
  // row cannot be asserted against. Guard rather than skip the whole test:
  // the gate rule above is the half this fixture exercises, and the diff half
  // starts covering itself the day a diff lands in the fixture.
  const diffEndpoint = page.locator(".ps-diff-endpoint").first();
  if (await diffEndpoint.count() > 0) {
    expect(await diffEndpoint.getAttribute("title")).toBe(
      (await diffEndpoint.textContent())?.trim()
    );
  }
});

test("43. the acks table shows expiry in the viewer's local time", async ({ page }) => {
  await page.goto("/dashboard-demo.html#acknowledgments");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#acks-table").count() === 0, "demo fixture is not in live mode");

  // 2026-05-09T09:14:22Z in Europe/Paris.
  await expect(page.locator("#acks-table")).toContainText("2026-05-09 11:14:22");
  await expect(page.locator("#acks-table")).toContainText("never");
});

const READ_KEY = "read-key-123456";
const ACK_KEY = "ack-ack-ack-ack";

/**
 * Serves the demo dashboard behind a mock of `[daemon] require_read_key = true`:
 * /api/status and /api/acks answer 401 without the read or the ack key, an ack
 * write answers 401 without the ack key. Wrapped after the demo mock, which
 * answers what the gate lets through. `__authPrompts` counts the auth modal's
 * `showModal` calls.
 */
async function serveReadGatedDemo(page: Page): Promise<() => Promise<number>> {
  const gate = `<script>(function () {
    var inner = window.fetch;
    window.fetch = function (input, init) {
      var url = typeof input === "string" ? input : (input && input.url) || "";
      var method = ((init && init.method) || "GET").toUpperCase();
      var key = init && init.headers && init.headers["X-API-Key"];
      var read = url.indexOf("/api/status") !== -1 || url.indexOf("/api/acks") !== -1;
      var refused = method === "GET"
        ? read && key !== "${READ_KEY}" && key !== "${ACK_KEY}"
        : url.indexOf("/ack") !== -1 && key !== "${ACK_KEY}";
      if (refused) return Promise.resolve(new Response(null, { status: 401 }));
      return inner(input, init);
    };
    window.__authPrompts = 0;
    var show = HTMLDialogElement.prototype.showModal;
    HTMLDialogElement.prototype.showModal = function () {
      if (this.id === "auth-modal") window.__authPrompts++;
      return show.call(this);
    };
  })();</script>`;
  await page.route("**/dashboard-demo.html", async (route) => {
    const response = await route.fetch();
    const body = (await response.text()).replace(
      '<script id="report-data"', gate + '<script id="report-data"');
    await route.fulfill({ response, body });
  });
  return () => page.evaluate(() => (window as any).__authPrompts as number);
}

test("44. a daemon gating its reads prompts for the key once, and not again after Cancel or Escape", async ({ page }) => {
  const prompts = await serveReadGatedDemo(page);
  const modal = page.locator("#auth-modal");
  const status = page.locator("#ps-daemon-status-text");
  const refresh = async () => {
    await page.locator("#ps-refresh-btn").click();
    await expect(page.locator("#ps-refresh-btn")).toBeEnabled();
  };

  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#ps-daemon-status").isVisible() === false, "not live mode");
  await expect(modal).toBeVisible();
  expect(await prompts()).toBe(1);

  // Cancel leaves a readable static report, and a refresh does not ask again.
  await page.locator("#auth-modal-cancel").click();
  await expect(modal).toBeHidden();
  await refresh();
  await expect(status).toHaveText("Authentication required");
  expect(await prompts()).toBe(1);
  await expect(modal).toBeHidden();
  await expect(page.locator("#findings-list")).not.toBeEmpty();

  // Escape is a keyboard Cancel: it declines the prompt the same way.
  await page.reload();
  await page.waitForSelector("[role=tablist]");
  await expect(modal).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
  await refresh();
  expect(await prompts()).toBe(1);
  await expect(modal).toBeHidden();

  // A new page load asks again, and the key it gets opens the reads.
  await page.reload();
  await page.waitForSelector("[role=tablist]");
  await expect(modal).toBeVisible();
  await page.locator("#auth-modal-key").fill(READ_KEY);
  await page.locator("#auth-modal-submit").click();
  await expect(status).toHaveText("Connected");
  await expect(modal).toBeHidden();
  expect(await prompts()).toBe(1);
});

test("45. a read key refused on an ack stays stored, and the prompt then takes the ack key", async ({ page }) => {
  const prompts = await serveReadGatedDemo(page);
  const modal = page.locator("#auth-modal");
  const error = page.locator("#auth-modal-error");
  const status = page.locator("#ps-daemon-status-text");
  const storedKey = () => page.evaluate(() => sessionStorage.getItem("perf-sentinel.daemon.api-key"));
  const ack = async () => {
    await page.locator("#findings-list .ps-fin-action-btn").first().click();
    await page.locator("#ack-modal-reason").fill("tracked in ops/1234");
    await page.locator("#ack-modal-kind").selectOption("other");
    await page.locator("#ack-modal-submit").click();
  };

  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");
  await page.locator("#auth-modal-key").fill(READ_KEY);
  await page.locator("#auth-modal-submit").click();
  await expect(status).toHaveText("Connected");

  // The read key is valid, only read-only: say so, and keep it.
  await ack();
  await expect(modal).toBeVisible();
  await expect(error).toContainText("can read but not acknowledge");
  expect(await prompts()).toBe(2);
  await page.locator("#auth-modal-cancel").click();
  await page.locator("#ack-modal-cancel").click();
  expect(await storedKey()).toBe(READ_KEY);
  await page.locator("#ps-refresh-btn").click();
  await expect(status).toHaveText("Connected");
  expect(await prompts()).toBe(2);

  // A wrong key fails the read and the write at once: one prompt, which
  // keeps its error.
  await ack();
  await expect(error).toContainText("can read but not acknowledge");
  await page.locator("#auth-modal-key").fill("wrong-key-123456");
  await page.locator("#auth-modal-submit").click();
  await expect(modal).toBeVisible();
  await expect(error).toHaveText("Invalid API key, please try again.");
  expect(await prompts()).toBe(4);

  // The ack key reads and writes: the pending ack goes through.
  await page.locator("#auth-modal-key").fill(ACK_KEY);
  await page.locator("#auth-modal-submit").click();
  await expect(page.locator("#ack-modal")).toBeHidden();
  await expect(status).toHaveText("Connected");
  expect(await storedKey()).toBe(ACK_KEY);
});

test("46. through the Hub relay, the report lists, acks and revokes with the session, and shows a refusal's reason", async ({ page }) => {
  const acks: Array<Record<string, string>> = [];
  const writes: Array<{ url: string; headers: Record<string, string>; body: any }> = [];
  let refuse = false;
  await page.route("**/api/sources/demo/acks**", async (route) => {
    const request = route.request();
    if (request.method() === "GET") {
      await route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(acks) });
      return;
    }
    const body = request.postDataJSON();
    writes.push({ url: request.url(), headers: request.headers(), body });
    if (refuse) {
      await route.fulfill({
        status: 403, contentType: "application/json",
        body: JSON.stringify({ detail: "You may not acknowledge findings at this source." })
      });
      return;
    }
    if (request.url().endsWith("/revoke")) acks.splice(acks.findIndex((a) => a.signature === body.signature), 1);
    else acks.push({ signature: body.signature, by: "alice", reason: body.reason, kind: body.kind, at: "2026-10-16T10:00:00Z" });
    await route.fulfill({ status: 204 });
  });
  const status = page.locator("#ps-daemon-status-text");

  await page.goto("/dashboard-relay.html#findings");
  await page.waitForSelector("[role=tablist]");
  await expect(status).toHaveText("Connected through the Hub");
  await expect(page.locator("#ps-logout-btn")).toBeHidden();

  const button = page.locator("#findings-list .ps-fin-action-btn").first();
  await button.click();
  await expect(page.locator("#ack-modal-by")).toBeHidden();
  await page.locator("#ack-modal-reason").fill("tracked in ops/1234");
  await page.locator("#ack-modal-kind").selectOption("intentional");
  await page.locator("#ack-modal-submit").click();
  await expect(page.locator("#ack-modal")).toBeHidden();
  expect(writes[0].url).toMatch(/\/api\/sources\/demo\/acks$/);
  expect(writes[0].headers["x-api-key"]).toBeUndefined();
  expect(writes[0].body.reason).toBe("tracked in ops/1234");
  expect(writes[0].body.by).toBeUndefined();
  expect(writes[0].body.kind).toBe("intentional");
  expect(typeof writes[0].body.signature).toBe("string");

  page.once("dialog", (dialog) => dialog.accept());
  await page.goto("/dashboard-relay.html#acknowledgments");
  await expect(page.locator("#acks-body tr")).toHaveCount(1);
  await expect(page.locator("#acks-body")).toContainText("alice");
  await expect(page.locator("#acks-body tr td").nth(2)).toHaveText("Intentional");
  await page.locator("#acks-body .ps-fin-action-btn.revoke").first().click();
  await expect(page.locator("#acks-body tr")).toHaveCount(0);
  expect(writes[1].url).toMatch(/\/acks\/revoke$/);
  expect(writes[1].body).toEqual({ signature: writes[0].body.signature });

  refuse = true;
  await page.locator("#tab-findings").click();
  await page.locator("#findings-list .ps-fin-action-btn").first().click();
  await page.locator("#ack-modal-reason").fill("no rights");
  await page.locator("#ack-modal-kind").selectOption("false_positive");
  await page.locator("#ack-modal-submit").click();
  await expect(page.locator("#ack-modal-error")).toHaveText("You may not acknowledge findings at this source.");
  await expect(page.locator("#auth-modal")).toBeHidden();
});

test("47. the ack modal refuses to submit without a kind", async ({ page }) => {
  // The kind has no default: a preselected value would put a verdict in the
  // operator's mouth. Submit must say so and leave the modal open.
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");

  await page.locator("#findings-list .ps-fin-action-btn:not(.revoke)").first().click();
  const kind = page.locator("#ack-modal-kind");
  await expect(kind).toHaveValue("");
  await expect(page.getByLabel("Kind")).toHaveCount(1);
  await page.locator("#ack-modal-reason").fill("tracked in ops/1234");
  await page.locator("#ack-modal-submit").click();
  await expect(page.locator("#ack-modal-error")).toContainText("Kind is required.");
  await expect(page.locator("#ack-modal")).toBeVisible();
  await expect(kind, "the refusal moves focus to the missing field").toBeFocused();
  // Moving focus can cut the alert short: the field itself must carry it.
  await expect(kind).toHaveAttribute("aria-invalid", "true");
  await expect(kind).toHaveAttribute("aria-describedby", "ack-modal-kind-hint ack-modal-error");
  await expect(page.locator("#ack-modal-reason")).not.toHaveAttribute("aria-invalid", "true");

  // Choosing a kind clears the refusal, and the hint stays described.
  await kind.selectOption("other");
  await expect(kind).not.toHaveAttribute("aria-invalid", "true");
  await expect(kind).toHaveAttribute("aria-describedby", "ack-modal-kind-hint");
  await expect(page.locator("#ack-modal-error")).toBeHidden();

  // Reopening starts unset again, even after a kind was chosen.
  await page.locator("#ack-modal-cancel").click();
  await page.locator("#findings-list .ps-fin-action-btn:not(.revoke)").first().click();
  await expect(kind).toHaveValue("");

  // Refused on kind, then the reason is emptied and the form resubmitted:
  // only the reason, now refused, points at the message.
  const reason = page.locator("#ack-modal-reason");
  await reason.fill("tracked in ops/1234");
  await page.locator("#ack-modal-submit").click();
  await expect(kind).toHaveAttribute("aria-invalid", "true");
  await reason.fill("");
  await page.locator("#ack-modal-submit").click();
  await expect(page.locator("#ack-modal-error")).toHaveText("Reason is required.");
  await expect(reason).toHaveAttribute("aria-invalid", "true");
  await expect(reason).toHaveAttribute("aria-describedby", "ack-modal-error");
  await expect(kind).not.toHaveAttribute("aria-invalid", "true");
  await expect(kind).toHaveAttribute("aria-describedby", "ack-modal-kind-hint");
});

test("48. the ack modal sends the chosen kind, and the acks table shows it", async ({ page }) => {
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");
  // The demo mock answers in-page, before the network, so page.route never
  // sees the POST: spy on the fetch the dashboard calls instead.
  await page.evaluate(() => {
    const inner = window.fetch;
    (window as any).__ackBodies = [];
    window.fetch = (input: any, init?: any) => {
      const url = typeof input === "string" ? input : input.url;
      if (/\/api\/findings\/[^/]+\/ack$/.test(url) && init && init.method === "POST") {
        (window as any).__ackBodies.push(JSON.parse(init.body));
      }
      return inner(input, init);
    };
  });

  await page.locator("#findings-list .ps-fin-action-btn:not(.revoke)").first().click();
  const sig = await page.locator("#ack-modal-sig").inputValue();
  await page.locator("#ack-modal-reason").fill("kept on purpose");
  // Keyboard only: focus the select and type the option's first letter,
  // which picks it on every platform (arrow keys open the menu on macOS).
  await page.locator("#ack-modal-kind").focus();
  await page.keyboard.press("i");
  await expect(page.locator("#ack-modal-kind")).toHaveValue("intentional");
  await page.locator("#ack-modal-submit").click();
  await expect(page.locator("#ack-modal")).toBeHidden();
  const bodies = await page.evaluate(() => (window as any).__ackBodies);
  expect(bodies).toHaveLength(1);
  expect(bodies[0].kind).toBe("intentional");

  await page.locator("#tab-acknowledgments").click();
  await expect(page.locator("#acks-table thead th").nth(2)).toHaveText(/^Kind/);
  const row = page.locator("#acks-body tr", { hasText: sig });
  await expect(row.locator("td").nth(2)).toHaveText("Intentional");
  // An ack written before kinds shows "-".
  const untyped = page.locator("#acks-body tr", { hasText: "redundant_sql:payment-svc" });
  await expect(untyped.locator("td").nth(2)).toHaveText("-");
});

test("49. the ack modal refuses an empty reason in its own alert and focuses the field", async ({ page }) => {
  // The form is novalidate, so the page, not a browser bubble, refuses an
  // empty reason. That has to stay heard and point at the field.
  await page.goto("/dashboard-demo.html#findings");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#findings-list .ps-fin-action-btn").count() === 0,
    "demo fixture is not in live mode");

  await page.locator("#findings-list .ps-fin-action-btn:not(.revoke)").first().click();
  const reason = page.locator("#ack-modal-reason");
  await page.locator("#ack-modal-kind").selectOption("intentional");
  await page.locator("#ack-modal-submit").click();
  await expect(page.locator("#ack-modal-error")).toHaveText("Reason is required.");
  await expect(page.locator("#ack-modal")).toBeVisible();
  await expect(reason).toBeFocused();
  await expect(reason).toHaveAttribute("aria-invalid", "true");
  await expect(reason).toHaveAttribute("aria-describedby", "ack-modal-error");

  // A reopened modal starts clean.
  await page.locator("#ack-modal-cancel").click();
  await page.locator("#findings-list .ps-fin-action-btn:not(.revoke)").first().click();
  await expect(reason).not.toHaveAttribute("aria-invalid", "true");
  await expect(reason).not.toHaveAttribute("aria-describedby", /./);
  await expect(page.locator("#ack-modal-error")).toBeHidden();

  // Typing into the refused field clears the refusal.
  await page.locator("#ack-modal-kind").selectOption("intentional");
  await page.locator("#ack-modal-submit").click();
  await expect(reason).toHaveAttribute("aria-invalid", "true");
  await page.keyboard.type("x");
  await expect(reason).not.toHaveAttribute("aria-invalid", "true");
  await expect(reason).not.toHaveAttribute("aria-describedby", /./);
  await expect(page.locator("#ack-modal-error")).toBeHidden();
});

test("50. the acks table shows a kind newer than the page as sent, never a prototype member", async ({ page }) => {
  // A daemon newer than this page may list a kind the page has no label for.
  // Showing it raw keeps it apart from an untyped ack ("-"), and a kind named
  // after an Object.prototype member must not resolve to one.
  await page.goto("/dashboard-demo.html#acknowledgments");
  await page.waitForSelector("[role=tablist]");
  test.skip(await page.locator("#acks-table").count() === 0, "demo fixture is not in live mode");

  await page.evaluate(async () => {
    for (const [sig, kind] of [["future-kind-sig", "wont_fix"], ["proto-kind-sig", "constructor"]]) {
      await fetch("/api/findings/" + sig + "/ack", {
        method: "POST",
        body: JSON.stringify({ reason: "seeded", kind }),
      });
    }
  });
  await page.locator("#ps-refresh-btn").click();
  const kindCell = (sig: string) =>
    page.locator("#acks-body tr", { hasText: sig }).locator("td").nth(2);
  await expect(kindCell("future-kind-sig")).toHaveText("wont_fix");
  await expect(kindCell("proto-kind-sig")).toHaveText("constructor");
});

test("51. the Overview lists a finding repeated across traces once", async ({ page }) => {
  // Detection is per trace, so a recurring problem is several findings. One row
  // each filled the top five with lines nothing told apart.
  await page.route("**/dashboard.html", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const repeated = body.replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        const worst = payload.report.findings.find((f: { severity: string }) => f.severity === "critical")
          ?? payload.report.findings[0];
        const copies = ["b", "c"].map((id) => ({ ...worst, trace_id: `${worst.trace_id}-${id}` }));
        payload.report.findings.push(...copies);
        return open + JSON.stringify(payload) + close;
      }
    );
    await route.fulfill({ response, body: repeated });
  });
  await loadDashboard(page, "#overview");
  const rows = page.locator(".ps-overview-finding");
  const labels = await rows.allInnerTexts();
  expect(labels.length).toBeGreaterThan(1);
  expect(new Set(labels).size, "every row must be distinct").toBe(labels.length);
  await expect(rows.filter({ hasText: "3 traces" })).toHaveCount(1);

  await rows.filter({ hasText: "3 traces" }).click();
  await expect(page.locator("#tab-findings")).toHaveAttribute("aria-selected", "true");
  await expect(page.locator("#explain-foot")).toContainText("detected in 3 traces");
});

test("the fix and its place in the code come before the trace tree", async ({ page }) => {
  await page.route("**/dashboard.html", async (route) => {
    const response = await route.fetch();
    const patched = (await response.text()).replace(
      /(<script id="report-data" type="application\/json">\s*)([\s\S]*?)(\s*<\/script>)/,
      (_match, open, json, close) => {
        const payload = JSON.parse(json);
        for (const f of payload.report.findings) {
          f.code_location = { filepath: "src/orders.py", lineno: 88 };
          f.suggested_fix = { pattern: "n_plus_one_sql", framework: "python_django", recommendation: "Use `select_related()`." };
        }
        return open + JSON.stringify(payload) + close;
      },
    );
    await route.fulfill({ response, body: patched });
  });
  await loadDashboard(page, "#findings");
  await page.locator("#findings-list .ps-row").first().click();
  const order = await page.locator("#findings-detail h3").allInnerTexts();
  const at = (name: string) => order.findIndex((t) => t.toLowerCase().startsWith(name));
  expect(at("where in the code")).toBeGreaterThan(-1);
  expect(at("suggested fix")).toBeGreaterThan(at("where in the code"));
  expect(at("explain")).toBeGreaterThan(at("suggested fix"));
  await expect(page.locator("#explain-detail-head")).toContainText("src/orders.py:88");
  expect(await page.locator("body").innerText()).not.toContain("// ");
});

test("rows outside the Findings list open from the keyboard", async ({ page }) => {
  await loadDashboard(page, "#overview");
  await page.locator(".ps-overview-finding").first().focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("#tab-findings")).toHaveAttribute("aria-selected", "true");
  await expect(page.locator("#explain-detail-head .ps-detail-h2")).toBeVisible();
});

test("a phone gets one column, no sideways scroll and the active tab in view", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  for (const tab of ["overview", "findings", "green"]) {
    await loadDashboard(page, `#${tab}`);
    const box = await page.evaluate((id) => {
      const active = document.getElementById(`tab-${id}`)!.getBoundingClientRect();
      const main = document.querySelector(".ps-main")!.getBoundingClientRect();
      return {
        overflow: document.documentElement.scrollWidth - document.documentElement.clientWidth,
        main: main.width, left: active.left, right: active.right,
      };
    }, tab);
    expect(box.overflow, tab).toBe(0);
    expect(box.main, tab).toBe(390);
    expect(box.left, tab).toBeGreaterThanOrEqual(0);
    expect(box.right, tab).toBeLessThanOrEqual(390);
  }
});
