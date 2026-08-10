---
id: SPEC-051
title: "Anchor Fragment Validation for Wikilinks"
status: implemented
---

# SPEC-051: Anchor Fragment Validation for Wikilinks

## Orientation

**Intent.** Make a wikilink with a `#heading` fragment verifiable before an
author publishes it. Today [[SPEC-001]] checks whether the destination page
exists, but not whether the destination page renders an element with the
fragment identifier.

**Scope.** This specification adds an anchor-only view to `zetl check`, adds
anchor failures to the normal check result, and gives authors a concrete
remedy for short stable artefact identifiers. It does not change the existing
Markdown renderer's heading-slug algorithm or make block (`^id`) references a
part of this validation surface.

**Controls digest.** A resolved destination page MUST contain the exact HTML
heading identifier emitted by the renderer. An unresolved destination remains
a dead-link diagnostic and MUST NOT also generate an anchor diagnostic. An
anchor error MUST explain how to use an explicit heading id such as
`{#oq-501}`.

The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT,
RECOMMENDED, MAY, and OPTIONAL in this document are to be interpreted as
described in BCP 14 (RFC 2119, RFC 8174) when, and only when, they appear in
all capitals.

## Requirements

### REQ-5101: Validate resolved heading fragments {#req-5101}

When `zetl check` runs, the system SHALL validate every `[[Page#Heading]]`
wikilink whose page resolves uniquely. The requested fragment SHALL be
normalised by the same heading-slug rule used by the HTML renderer and SHALL
match one of the destination page's rendered heading ids. A destination page
that does not resolve SHALL remain solely a dead-link result.

Trace:

- [[SPEC-051-anchor-fragment-validation#TEST-5101]]
- [[SPEC-051-anchor-fragment-validation#CON-5101]]

### REQ-5102: Give authors an actionable anchor remedy {#req-5102}

For each unresolved heading fragment, the system SHALL report the source file,
source line, resolved destination page, and rendered fragment. The diagnostic
SHALL state that an author can either link the complete heading text or add an
explicit lower-case heading id, for example:

```markdown
### OQ-501: Does the legacy envelope migrate? {#oq-501}
```

Trace:

- [[SPEC-051-anchor-fragment-validation#TEST-5102]]

### REQ-5103: Expose anchor validation to authors and CI {#req-5103}

`zetl check --anchors` SHALL show only anchor diagnostics. An unfiltered
`zetl check` SHALL include anchor diagnostics, summary count, and failure
status so an existing CI check fails without a separate command.

Trace:

- [[SPEC-051-anchor-fragment-validation#TEST-5103]]

## Contract

### CON-5101: Rendered-heading identifier set {#con-5101}

For one destination Markdown document, the accepted identifier set is the
ordered set emitted by the normal HTML heading renderer:

1. An explicit Markdown heading attribute `{#id}` contributes `id`.
2. A heading without an explicit attribute contributes its lower-case,
   punctuation-collapsed slug.
3. Later auto-generated duplicates use the renderer's `-N` suffix.

The validator SHALL compare the normalised wikilink fragment to this set. It
MUST share the renderer's implementation of heading normalisation so the
checker cannot approve a link the browser cannot follow.

## Test specification

### TEST-5101: Generated heading target {#test-5101}

Given `[[Target#Mission Statement]]` and a destination `## Mission Statement`,
the anchor check passes. Given `[[Target#Missing]]` and no matching heading,
it reports one error at the source link.

### TEST-5102: Explicit short heading id {#test-5102}

Given `[[Target#OQ-501]]` and destination
`### OQ-501: Open question {#oq-501}`, the anchor check passes. Given the
same destination without `{#oq-501}`, the error includes the explicit-id
example and the rendered `oq-501` fragment.

### TEST-5103: Command and failure surface {#test-5103}

`zetl check --anchors` prints anchor diagnostics without unrelated health
classes. A default `zetl check` includes them in its summary and returns a
non-zero exit code at `--fail-on error`.

## Amendment Channels

The repository maintainer may amend this specification through a reviewed
change. No amendment may weaken the requirement that a successful check and a
browser-rendered anchor use the same identifier algorithm.
