/**
 * The legal texts in English, the reference version. Translations live next to
 * this file (fr.tsx, de.tsx...) with the same sections and the same values
 * from details.ts; section titles come from the site dictionary (legal.toc).
 */
import { CHECKOUT_PROVIDER, HOST, REFUND_DAYS, SELLER } from "../details";
import { PRICE } from "../../data";
import { Section, V, type LegalToc } from "../parts";

export default function Body({ toc }: { toc: LegalToc }) {
  return (
    <>
    <Section id="imprint" title={toc.imprint}>
      <p>
        This site and the Glint app are published by <V>{SELLER.name}</V>, <V>{SELLER.status}</V>, <V>{SELLER.address}</V>.
      </p>
      <ul>
        <li>
          Email: <V>{SELLER.email}</V>
        </li>
        <li>
          Registration: <V>{SELLER.registration}</V>
        </li>
        <li>
          VAT: <V>{SELLER.vat}</V>
        </li>
        <li>
          Publication director: <V>{SELLER.director}</V>
        </li>
      </ul>
      <p>
        Hosting: <V>{HOST.name}</V>, <V>{HOST.address}</V>, <V>{HOST.contact}</V>.
      </p>
      <p>
        Glint is not affiliated with Apple Inc. or Microsoft Corporation. Windows is a trademark of Microsoft Corporation. Glint is compatible with Wallpaper Engine but is not affiliated with or endorsed by its makers; Wallpaper Engine is a trademark of its owner. App names and icons shown on this site belong to their
        owners and illustrate what the dock looks like.
      </p>
    </Section>

    <Section id="terms" title={toc.terms}>
      <p>These terms apply to every purchase of Glint Pro. By buying, you accept them.</p>
      <h3>What you buy</h3>
      <p>
        Glint is free to download and use. Glint Pro is a lifetime license key that unlocks every widget, every dock style and every accent color in the app, on Windows 11. It
        is a digital product delivered by email; nothing is shipped.
      </p>
      <h3>Price and payment</h3>
      <p>
        Pro costs {PRICE}, paid once. There is no subscription. The final price, including any VAT due in your country, is shown before you pay. Payment is handled by{" "}
        <V>{CHECKOUT_PROVIDER.name}</V>, which acts as the reseller (Merchant of Record): it sells the license in its own name, collects the payment and handles taxes and
        invoices. Its own terms apply to the payment.
      </p>
      <h3>Delivery</h3>
      <p>Your license key is sent to the email address you give at checkout, right after payment. Paste it in Glint's Settings to unlock Pro; no reinstall is needed.</p>
      <h3>Updates</h3>
      <p>Pro includes every future update of the app, at no extra cost, for as long as Glint is offered.</p>
      <h3>Legal guarantee of conformity</h3>
      <p>
        Glint must work as described on this site. If it does not, you are entitled to have it brought into conformity, or to a price reduction or a refund, under the EU
        rules on digital content (Directive (EU) 2019/770) as applied in your country. Write to <V>{SELLER.email}</V>.
      </p>
      <h3>Disputes</h3>
      <p>
        Contact us first at <V>{SELLER.email}</V>; most problems are solved there. If not, consumers can turn, free of charge, to the consumer mediator <V>{SELLER.mediator}</V>.
        These terms are governed by the law of <V>{SELLER.law}</V>. If you are a consumer living in another EU country, you keep the protection of the mandatory rules of your
        country of residence, and you can bring a claim before its courts.
      </p>
    </Section>

    <Section id="withdrawal" title={toc.withdrawal}>
      <p>
        As a consumer in the EU, you normally have 14 days to withdraw from an online purchase. For digital content supplied immediately, this right ends once the supply has
        begun, if you asked for immediate access and acknowledged that you lose the right (Directive 2011/83/EU, art. 16(m)). At checkout you are asked to confirm both, so
        that your key can be sent at once: once the key is delivered, the legal right of withdrawal no longer applies.
      </p>
      <p>
        Even so, if Pro doesn't suit you, write to <V>{SELLER.email}</V> within <V>{REFUND_DAYS}</V> days of your purchase and you will get a full refund, no questions asked. Your
        key is then deactivated.
      </p>
    </Section>

    <Section id="privacy" title={toc.privacy}>
      <p>
        The controller of the personal data described here is <V>{SELLER.name}</V>, <V>{SELLER.address}</V>, <V>{SELLER.email}</V>. We collect as little as we can.
      </p>
      <h3>On this site</h3>
      <ul>
        <li>No account, no analytics, no advertising and no tracking. Fonts are served from this site, not from a third party.</li>
        <li>
          Our host keeps technical logs (IP address, date, page requested) for security, for a short period. Legal basis: our legitimate interest in keeping the site safe
          (GDPR art. 6(1)(f)).
        </li>
        <li>
          The live widgets on the home page run the real app code in your browser. The Clock & Weather widget asks Open-Meteo (open-meteo.com) for the weather, which means
          your browser sends it your IP address. Nothing comes to us.
        </li>
      </ul>
      <h3>When you buy Pro</h3>
      <p>
        <V>{CHECKOUT_PROVIDER.name}</V> collects your name, email, billing country and payment details to process the payment, as an independent controller under its own
        policy (<V>{CHECKOUT_PROVIDER.privacy}</V>). We receive your email, the license key issued and the order details, to deliver the key, help you if you lose it and meet
        our accounting duties. Legal bases: performance of the contract and our legal obligations (GDPR art. 6(1)(b) and (c)). Order records are kept for as long as the law
        requires (10 years for accounting in France); support emails for 3 years after our last exchange.
      </p>
      <h3>In the app</h3>
      <p>
        Glint runs on your PC and keeps your layout and settings there. It contacts outside services only for features you turn on (for example a weather location or a
        service you connect to a widget), and checks GitHub for updates. Keys you enter for those services are stored in the Windows Credential Manager on your PC and never
        sent to us.
      </p>
      <h3>Your rights</h3>
      <p>
        You can ask to access, correct or delete your data, to restrict or object to its use, and to receive it in a portable format, by writing to <V>{SELLER.email}</V>. You
        can also complain to <V>{SELLER.dpa}</V>.
      </p>
    </Section>

    <Section id="cookies" title={toc.cookies}>
      <p>
        This site sets no cookies. The live widgets may keep their own state in your browser's local storage (for example a running focus timer) once you use them; it stays on your
        device and you can clear it from your browser at any time.
      </p>
    </Section>
    </>
  );
}
