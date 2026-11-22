/**
 * Everything the legal pages need to know about the seller, in one place.
 * Values in [brackets] are placeholders: the page shows them in a dashed box
 * until they are filled in. Fill them before launch.
 */
export const SELLER = {
  /** Legal name: your full name (sole trader) or company name. */
  name: "[Seller name]",
  /** e.g. "Sole trader (micro-entrepreneur)" or "SAS with a capital of €1,000". */
  status: "[Legal status]",
  address: "[Postal address]",
  email: "[Contact email]",
  /** Company registration number (SIREN/SIRET in France). */
  registration: "[Registration number]",
  /** EU VAT number, or "VAT not applicable, art. 293 B of the French CGI". */
  vat: "[VAT number or exemption]",
  /** Person responsible for the site's content. */
  director: "[Publication director]",
  /** Supervisory authority for data protection complaints in your country. */
  dpa: "[Data protection authority, e.g. CNIL, www.cnil.fr]",
  /** Consumer mediator the seller has joined (required in France). */
  mediator: "[Consumer mediator name and website]",
  /** Country whose law governs the contract. */
  law: "[Country]",
};

export const HOST = {
  name: "[Hosting provider]",
  address: "[Host address]",
  contact: "[Host phone or website]",
};

/**
 * The checkout. A Merchant of Record (Polar, Lemon Squeezy, Paddle) sells in
 * its own name and handles VAT; the texts below say so.
 */
export const CHECKOUT_PROVIDER = {
  name: "[Polar or Lemon Squeezy]",
  privacy: "[Provider privacy policy URL]",
};

/** Refunds beyond the law (a goodwill window, in days), or remove the paragraph. */
export const REFUND_DAYS = "[14]";

/** ISO date; each language writes it its own way. */
export const UPDATED = "2026-11-20";
