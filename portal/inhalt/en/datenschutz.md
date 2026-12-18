## Controller

{{ hersteller.titel }} {{ hersteller.name }}, {{ hersteller.firma }}, {{ hersteller.strasse }}, {{ hersteller.plz }} {{ hersteller.ort }}, Austria. Email: [{{ hersteller.dienst_email }}](mailto:{{ hersteller.dienst_email }}), phone: {{ hersteller.telefon }}.

PPC-Seal runs on its own server in Austria. There are no processors, no third-party providers for fonts, statistics or advertising, and no transfers to third countries.

## Visiting the website

When you visit the website, the server processes technically necessary connection data: IP address, time, requested address, status code, browser identifier. Purpose: delivering the pages and preventing attacks and abuse (for example limiting excessive requests). Legal basis: legitimate interest in secure operation (Art. 6(1)(f) GDPR). Logs are deleted after 30 days at the latest, unless a specific attack has to be investigated.

## Cookies

The public pages set no cookies. After you sign in to your account, a single, technically necessary session cookie is set, which becomes invalid when you sign out or after 12 hours at the latest. There are no tracking or advertising cookies; consent is therefore not required (Section 165(3) TKG 2021).

## Account requests

When you request an account, we process the details from the form: type of business, name as registered, legal form, address, contact person, email address, phone number, the official proofs you provide (type, register, number, link), information about your software and your language. Purpose: verifying your identity as a business and setting up the account. Legal basis: pre-contractual measures and performance of the contract of use (Art. 6(1)(b) GDPR). We do not ask for a photo or a copy of an ID.

We compare your details with the public official registers you name (for example the European Commission's VIES for VAT numbers). Only the number and, where applicable, your business name are sent to the register concerned.

Retention: unconfirmed requests 7 days, rejected requests 6 months (to trace repeated requests), accepted requests until the account is deleted.

## Account and sign-in

For sign-in we store the public key of your passkey (never the private key, never biometric data), your email address for confirmation codes, and security events (sign-in, failed codes, access resets, deletion) without content. Confirmation codes and invitation links are stored only as hashes. Security logs are deleted after 90 days. Legal basis: Art. 6(1)(b) and (f) GDPR.

## Sealed hashes and the public log

For each seal we receive a SHA-256 hash and optionally a label you choose (please do not use personal data), and store the time, the position in the log and the link to your account via a random tenant identifier.

**The log is public and immutable.** The hash and the random tenant identifier remain permanently in the public transparency log; this is the only way all proofs stay verifiable for everyone. These entries cannot technically be deleted, not even when you delete your account. **When you delete your account, only the link** between the entries and you is removed: the tenant identifier is random and can no longer be attributed to any person or business afterwards. A hash does not reveal the content of your document as long as the document is neither public nor guessable.

## Emails

We send emails (confirmations, codes, replies to requests) through our own mail service M-Con on the same server. The sender is {{ hersteller.dienst_email }}. Messages are stored there briefly to trace delivery.

## Support and access reset

For support requests we process your contact details and your message to handle the request (Art. 6(1)(b) GDPR). For an access reset we verify your identity personally, for example by calling back the phone number on record. Support cases are deleted 12 months after closing, or immediately when the account is deleted.

## Deleting your account

You can delete your account permanently at any time in your account area. Account data, passkeys, sessions, request data and support cases are deleted. Entries in the public log remain as described above, without any link to you.

## Your rights

You have the right of access (Art. 15 GDPR), rectification (Art. 16), erasure (Art. 17), restriction (Art. 18), data portability (Art. 20) and to object to processing based on legitimate interests (Art. 21). For the public log, the right to erasure applies only to a limited extent, because the entries are necessary for verifying all proofs and can no longer be attributed to a person after the account is deleted (Art. 11 and Art. 17(3) GDPR).

Please contact [{{ hersteller.dienst_email }}](mailto:{{ hersteller.dienst_email }}). You can also lodge a complaint with the supervisory authority: Austrian Data Protection Authority (Datenschutzbehörde), Barichgasse 40–42, 1030 Vienna, Austria, [www.dsb.gv.at](https://www.dsb.gv.at).

## Security

Connections are encrypted with TLS. On the server, all services are separated from each other and secured with secret keys. Details are in the open source code.

## Language

The German version of this notice is legally binding.
