// Entry of the module's browser code: the frame imports modules/members/members.js.
// Two pages use it: `my-membership` shows the caller's own member data, `setup` the fee classes
// and the departments with their heads. Both only read; the server checks every request.
import { I3cmElement, el, fetchAll, objectHref } from "@i3cm/ui";

/** One membership in the answer of `myMembership`. */
interface OwnMembership {
  entryDate: string;
  exitDate: string | null;
  feeClass: string;
  annualFee: { amount: string; currency: string } | null;
}

/** The answer of `myMembership`. */
interface OwnData {
  firstName: string;
  lastName: string;
  memberNumber: string;
  salutation: string | null;
  departments: string[];
  memberships: OwnMembership[];
}

/** A row of a list route: id and display name. */
interface Summary {
  id: string;
  displayName: string;
}

/** Runs `f` over `items` with at most `limit` requests at a time; results in the order of `items`. */
async function inBatches<T, R>(items: T[], f: (item: T) => Promise<R>, limit = 8): Promise<R[]> {
  const out: R[] = [];
  for (let i = 0; i < items.length; i += limit) out.push(...(await Promise.all(items.slice(i, i + limit).map(f))));
  return out;
}

/** The text of an error answer, with its hint where the server gives one. */
function errorText(e: unknown): string {
  const err = e as { description?: string | null; hint?: string | null; message?: string };
  const text = err.description ?? err.message ?? String(e);
  return err.hint ? `${text} ${err.hint}` : text;
}

/** An amount of money in the caller's language. */
function money(lang: string, fee: { amount: string; currency: string } | null): string {
  if (!fee) return "";
  const n = Number(fee.amount);
  if (!Number.isFinite(n)) return `${fee.amount} ${fee.currency}`;
  try {
    return new Intl.NumberFormat(lang || undefined, { style: "currency", currency: fee.currency }).format(n);
  } catch {
    return `${fee.amount} ${fee.currency}`;
  }
}

/**
 * `<members-my-membership>`: the caller's own member data from the operation `myMembership`
 * (a data source: it only reads, and only the caller's own person). A caller who is not a member
 * gets a short note instead of an error.
 */
class MyMembership extends I3cmElement {
  private loaded = false;

  override update(): void {
    if (!this.api || this.loaded) return;
    this.loaded = true;
    void this.load();
  }

  private async load(): Promise<void> {
    this.replaceChildren(el("p", { class: "members-status" }, this.t("members-page-loading")));
    try {
      const res = await this.api("/v1/modules/members/ops/myMembership", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: "{}",
      });
      this.show((await res.json()) as OwnData);
    } catch (e) {
      const notMember = (e as { error_id?: string | null }).error_id === "members.not_a_member";
      this.replaceChildren(el("p", { class: notMember ? "members-status" : "members-error" },
        notMember ? this.t("members-my-not-a-member") : errorText(e)));
    }
  }

  private show(d: OwnData): void {
    const row = (label: string, value: string) => el("tr", {}, el("th", { scope: "row" }, label), el("td", {}, value));
    const date = (s: string | null) => s ? new Date(`${s}T12:00:00`).toLocaleDateString(this.lang || undefined) : "";
    const memberships = d.memberships.map((m) => el("tr", {},
      el("td", {}, date(m.entryDate)), el("td", {}, date(m.exitDate)),
      el("td", {}, m.feeClass), el("td", {}, money(this.lang, m.annualFee))));
    this.replaceChildren(
      el("h2", {}, `${d.firstName} ${d.lastName}`),
      el("table", { class: "members-own" },
        row(this.t("members-my-member-number"), d.memberNumber),
        row(this.t("members-my-salutation"), d.salutation ?? ""),
        row(this.t("members-my-departments"), d.departments.join(", "))),
      el("h3", {}, this.t("members-my-memberships")),
      d.memberships.length
        ? el("table", { class: "members-own-memberships" },
          el("tr", {}, el("th", {}, this.t("members-my-entry")), el("th", {}, this.t("members-my-exit")),
            el("th", {}, this.t("members-my-fee-class")), el("th", {}, this.t("members-my-annual-fee"))),
          memberships)
        : el("p", { class: "members-status" }, this.t("members-my-no-memberships")));
  }
}

/**
 * `<members-setup>`: the fee classes and the departments with their heads, each a link to the
 * object in the frame, where the registrar changes it. Shows what the caller may read.
 */
class Setup extends I3cmElement {
  private loaded = false;

  override update(): void {
    if (!this.api || this.loaded) return;
    this.loaded = true;
    void this.load();
  }

  private link(s: Summary): HTMLElement {
    return el("a", { href: objectHref(s.id) }, s.displayName);
  }

  private async load(): Promise<void> {
    this.replaceChildren(el("p", { class: "members-status" }, this.t("members-page-loading")));
    try {
      const classes = await fetchAll<Summary>(this.api, "/v1/types/members%3AFeeClass/objects");
      const departments = await fetchAll<Summary>(this.api, "/v1/types/members%3ADepartment/objects");
      const heads = await inBatches(departments.items, (d) =>
        fetchAll<Summary>(this.api, `/v1/objects/${encodeURIComponent(d.id)}/ends/heads`));
      const truncated = classes.truncated || departments.truncated || heads.some((h) => h.truncated);
      this.replaceChildren(
        el("h2", {}, this.t("members-setup-fee-classes")),
        classes.items.length
          ? el("ul", { class: "members-setup-list" }, classes.items.map((c) => el("li", {}, this.link(c))))
          : el("p", { class: "members-status" }, this.t("members-setup-none")),
        el("h2", {}, this.t("members-setup-departments")),
        departments.items.length
          ? el("table", { class: "members-setup-departments" },
            el("tr", {}, el("th", {}, this.t("members-setup-department")), el("th", {}, this.t("members-setup-heads"))),
            departments.items.map((d, i) => el("tr", {},
              el("td", {}, this.link(d)),
              el("td", {}, heads[i].items.length
                ? heads[i].items.flatMap((h, j) => j ? [", ", this.link(h)] : [this.link(h)])
                : this.t("members-setup-no-heads")))))
          : el("p", { class: "members-status" }, this.t("members-setup-none")),
        ...(truncated ? [el("p", { class: "members-status" }, this.t("members-setup-truncated"))] : []));
    } catch (e) {
      this.replaceChildren(el("p", { class: "members-error" }, errorText(e)));
    }
  }
}

customElements.define("members-my-membership", MyMembership);
customElements.define("members-setup", Setup);
