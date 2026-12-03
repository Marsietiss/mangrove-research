# Notes on MRL-1.0 (for the Owner; not part of the license)

Prepared with AI assistance, not by a lawyer. It is written to be internally consistent and compatible with the GPL,
but it has not been reviewed by counsel in the Owner's jurisdiction.

## What changed from the draft
- Acceptance by access: the license is also a contract, so confidentiality binds Authorized Parties even where
  copyright in AI-assisted text is uncertain (section 4(d)).
- Confidentiality section with the usual exceptions (public, prior knowledge, third party, independent development,
  legal compulsion) and a five-year tail (trade secrets: while they remain secret).
- External services: no submission of Confidential Information to services that retain or train on it, unless
  approved (section 3(e)).
- GPL: section 6(c) uses GPL-3.0 section 2 ("conveying ... for the sole purpose of having them make modifications
  exclusively for you ... under your direction and control"). That is the one GPL-compatible way to share private
  GPL-covered code with collaborators without them gaining the right to redistribute it. Any other conveyance of
  Covered Code carries full GPL rights; the license says so instead of pretending otherwise.
- Explicit no-rights clause for third-party confidential information (vendor documentation), section 6(d).
- Governing law, injunctive relief, severability, entire terms, no waiver.

## Limits the license cannot fix
1. Governing law is defined by the Owner's habitual residence, because the Owner's country is not recorded here.
   Naming the country (and courts) explicitly is stronger; edit section 12(a) once decided.
2. The Owner is identified by the GitHub account. Enforcement would require proving who controls it; a legal name
   can be added privately to the written grants.
3. AI-generated text may have little or no copyright protection in some jurisdictions. The contract and
   confidentiality terms carry the protection in that case.
4. Kit-derived paraphrase: this license grants nothing in it and cannot cure any restriction under the vendor's own
   terms (PROVENANCE.md "Kit-derived", uncertainty 1).
5. Already-published versions (PROVENANCE.md uncertainty 2) stay under the license they were published under.
6. Collaborators who already received GPL-covered code in other places (ACCESS-REGISTER.md) received it under the
   GPL; MRL-1.0 does not change that.

## Before granting access to anyone
Record the grant in ACCESS-REGISTER.md first, with the written terms (section 1 "Authorized Party", section 8).
