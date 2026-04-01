---
stepsCompleted: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
lastStep: 14
completedAt: '2026-03-29'
inputDocuments:
  - business_spec.md
  - technical_spec.md
  - Merit_api.md
---

# UX Design Specification — Julia-Merit

**Author:** Viktoriamedvedeva
**Date:** 2026-03-29

---

## Executive Summary

### Project Vision

A single-page web application that replaces manual invoice data entry into Merit Aktiva. The accountant uploads a PDF invoice, reviews AI-extracted data in a pre-filled form alongside the original PDF, and submits to Merit with one click. The entire workflow completes in under one minute with zero training required.

### Target Users

**Primary user:** Company accountant (single user)
- Non-technical — no IT background, will not read documentation
- Processes ~30 invoices/month (mix of sales and purchase)
- Works at a desktop computer during office hours (09:00–18:00 EET)
- Expert at knowing what invoice data should look like — not expert at using software
- Likely processes invoices in batches when they arrive by email

### Key Design Challenges

1. **Trust gap:** The accountant is responsible for financial accuracy. AI-extracted data must be presented transparently alongside the original PDF so every field can be visually verified against the source document before submission.
2. **Error recovery:** When AI misreads a field, the accountant must spot it by comparing with the PDF and fix it inline without leaving the form. No multi-step correction flows.
3. **Zero-learning-curve:** The interface must be self-evident on first use. No onboarding, no tooltip chains, no settings. Upload area, PDF preview, form, submit button — nothing else.
4. **Future batch support:** v1 handles one invoice at a time, but the UI must not block a future batch mode where 5-10 PDFs are uploaded and processed sequentially.

### Design Opportunities

1. **Split-screen verification:** PDF preview on the left, editable form on the right. The accountant's eye naturally moves from source to extracted data — the most intuitive verification pattern.
2. **Single-screen workflow:** Upload → review → submit → confirmation all on one page with visual state transitions. No navigation, no menus, no routing.
3. **Batch-ready architecture (v2):** After successful submission, the UI clears for the next invoice. Future batch mode adds a queue indicator but the core review-and-submit flow stays identical.
4. **Instant feedback loop:** Success displays the Merit invoice ID immediately. Failure shows a readable error. The accountant always knows exactly what happened.

## Core User Experience

### Defining Experience

The core interaction is a split-screen verification flow: the accountant drops a PDF, the original renders on the left, and the AI-extracted form appears on the right. The accountant's eyes scan left-to-right — source to extracted data — verifying fields in seconds. One click submits. The form clears. Next invoice.

### Platform Strategy

- **Platform:** Desktop web browser (Chrome, Firefox, Safari)
- **Input:** Mouse and keyboard only — no touch optimization needed
- **Connectivity:** Always online — backend and external APIs require internet
- **Offline:** Not supported, not needed
- **Responsive:** Not required — desktop-only, minimum viewport ~1200px for comfortable split-screen

### Effortless Interactions

- **Drag-and-drop upload** — no file picker dialogs, no pre-configuration. Drop the PDF, extraction starts automatically.
- **Invoice type auto-detected** — AI determines sales vs. purchase. The form adapts without user input.
- **Tax rate auto-resolved** — the form shows human-readable tax percentages (e.g. "20% VAT"), not Merit GUIDs. Backend maps silently.
- **Form auto-clears after submit** — upload area reappears immediately. No "new invoice" button, no navigation. Ready for the next PDF.

### Critical Success Moments

1. **First upload** — PDF drops, form fills in ~5 seconds, fields are correct. Trust begins.
2. **First submit** — Clicks Confirm, Merit invoice ID appears. Checks Merit Aktiva — invoice is there. Trust confirmed.
3. **First error catch** — AI misreads a number. Accountant spots it instantly because the PDF is right next to the form. Fixes inline, submits. "I'm still in control."

### Experience Principles

1. **Show, don't hide** — The original PDF is always visible. Every extracted field is editable. Nothing happens that the accountant can't verify against the source.
2. **One screen, one flow** — No navigation, no pages, no tabs. Upload → review → submit → done. State transitions happen in place.
3. **Silence is confidence** — Success is calm (invoice ID appears quietly). Errors speak up (clear message, no jargon). No unnecessary celebrations or animations.
4. **Ready for the next one** — After submission, the UI resets to the upload state. The workflow is a loop, not a destination.

## Desired Emotional Response

### Primary Emotional Goals

- **"This just works"** — Calm efficiency. The tool is invisible; the invoices are the focus.
- **Control** — The accountant is the decision-maker, not the AI. Every field is verifiable, every submission is a conscious choice.
- **Relief** — A stack of 10 invoices done in 10 minutes instead of an hour. The dread of invoice day is gone.

### Emotional Journey Mapping

| Stage | Desired Feeling | Design Response |
|---|---|---|
| First time seeing the app | "This looks simple" | Minimal UI — just a drop zone, nothing else |
| Uploading first PDF | Curiosity, mild excitement | Immediate feedback — spinner with "Extracting..." |
| Seeing the form fill in | Impressed → trust building | Fields populate visibly, PDF appears alongside |
| Verifying against PDF | Confidence, control | Split-screen layout, clear field labels, required markers |
| Clicking Submit | Decisiveness | Single clear button, disabled until form is valid |
| Seeing invoice ID | Satisfaction, relief | ID displayed prominently, form clears for next |
| Processing the 5th invoice | Flow state, routine | Consistent experience — no surprises, no variation |
| When something goes wrong | "I know what happened" | Clear error message in plain language, form stays intact |

### Micro-Emotions

- **Confidence over confusion** — The accountant always knows what's happening and what to do next. No ambiguous states.
- **Trust over skepticism** — The PDF is always visible next to the form. The accountant verifies, not the AI.
- **Accomplishment over frustration** — Every successful submission is a small win. The workflow loop reinforces progress.

### Design Implications

- **Confidence** → Clear visual hierarchy, obvious required fields, disabled submit until valid, no hidden states
- **Trust** → PDF always visible, all fields editable, no auto-submit, accountant explicitly confirms
- **Calm** → Minimal color palette, no animations, no notifications, no gamification. Professional and quiet.
- **Control** → Every field is editable. Error messages explain what went wrong. Form data is never lost on error.

### Emotional Design Principles

1. **Professional calm over consumer excitement** — This is an accounting tool, not a social app. The UI should feel like a well-organized desk, not a dashboard with widgets.
2. **Predictability is comfort** — Every invoice follows the exact same flow. No variations, no special cases in the UI. Routine breeds confidence.
3. **Errors are informative, never alarming** — When something goes wrong, the message explains what happened and what to do. The form data stays intact. Nothing is lost.
4. **The tool disappears** — The best outcome is that the accountant forgets the tool exists and just thinks about invoices. The UI gets out of the way.

## UX Pattern Analysis & Inspiration

### Inspiring Products Analysis

**AI Chat Apps (Claude, ChatGPT)**
- Single input → rich output. Drop a file or type a message, system does the work. Minimal user effort for maximum result.
- Immediate visible feedback. Responses stream in real-time — the user always knows the system is working.
- Clean, uncluttered UI. The input area dominates. No toolbars, no settings, no navigation competing for attention.
- Progressive disclosure. Advanced features exist but don't clutter the primary flow.

**Document Scanner Apps (CamScanner, Adobe Scan)**
- Scan → preview → export. The "capture and review" pattern maps directly to "upload and review."
- The source document is always visible during the review step.

**Professional Work Tools (Notion, Linear)**
- Calm, professional design language. Muted color palette, clean typography, generous whitespace.
- Information density without visual noise. Every element earns its place.

### Transferable UX Patterns

| Pattern | Source | Application in Julia-Merit |
|---|---|---|
| Single input dominates the screen | Claude/ChatGPT | Drop zone fills the entire page on first load |
| Immediate visible feedback | Claude streaming | Loading state with "Extracting..." during AI processing |
| Clean, minimal chrome | Claude/ChatGPT | No header nav, no sidebar, no settings on main screen |
| Source-beside-output | Document scanners | PDF preview left, form right — split-screen verification |
| Clear field labeling | Google Forms | Required fields marked, labels above inputs, logical grouping |
| Professional calm | Notion/Linear | Muted palette, clean type, no decorative elements |

### Anti-Patterns to Avoid

1. **Dashboard syndrome** — No charts, no stats, no "invoices processed this month" widgets. This is a tool, not a dashboard.
2. **Wizard/multi-step flows** — No "Step 1 of 3" progress bars. Everything happens on one screen.
3. **Modal overload** — No confirmation dialogs ("Are you sure?"). The Confirm button means confirm. One click, done.
4. **Onboarding tours** — No tooltip walkthroughs, no "click here to start" overlays. The UI must be self-evident.
5. **Feature creep in the UI** — No settings gear icon, no profile menu, no hamburger menu. If it's not upload/review/submit, it doesn't exist on screen.

### Design Inspiration Strategy

**Adopt:**
- Claude's "single input dominates" pattern → drop zone is the hero element
- Claude's immediate feedback → visible extraction progress
- Scanner apps' source-beside-output → split-screen PDF + form
- Notion's professional calm → muted, quiet visual design

**Adapt:**
- Claude's streaming output → form fields appear when extraction completes (not streaming, but the "result appears" moment should feel snappy)
- Google Forms' field patterns → adapted for invoice-specific field grouping (header fields, then line items table)

**Avoid:**
- Any consumer app patterns (gamification, badges, streaks)
- Any SaaS patterns (dashboards, analytics, user profiles)
- Any enterprise patterns (complex navigation, role-based views, admin panels)

## Design System Foundation

### Design System Choice

**Tailwind CSS** — utility-first CSS framework, no JavaScript framework dependency.

### Rationale for Selection

1. **Works with vanilla HTML/JS** — the tech spec specifies no frontend framework. Tailwind adds professional styling without adding architectural complexity.
2. **Self-documenting** — `class="flex gap-4 p-6 bg-white rounded-lg shadow"` reads like a description of what the element looks like. Future maintainers understand the UI by reading the HTML.
3. **Professional defaults** — consistent spacing scale, clean typography, sensible color palette. The app looks like it was designed by someone who knows what they're doing, with minimal effort.
4. **No CSS files to maintain** — all styling is inline via utility classes. No separate stylesheet that drifts out of sync with the HTML.
5. **Tiny production footprint** — Tailwind purges unused classes. Final CSS is a few KB.

### Implementation Approach

- Include Tailwind via CDN for v1 (single `<script>` tag — no build step needed)
- Use Tailwind's default color palette and spacing scale — no custom theme needed
- Leverage built-in form plugin for consistent input/select/button styling
- Use flexbox utilities for the split-screen layout (PDF left, form right)

### Customization Strategy

**No customization needed for v1.** Tailwind's defaults produce a clean, professional look that matches the "calm, minimal" emotional design goals. The default gray/blue palette is appropriate for an accounting tool.

**If customization is needed later:**
- Extend via `tailwind.config.js` — add company colors or adjust spacing
- No breaking changes — additive customization only

## Defining User Experience

### Defining Experience

**"Drop a PDF, see the form fill itself, glance at the PDF to confirm, click Submit."**

The accountant describes it to a colleague: "I just drop the invoice and it fills everything in. I check it against the PDF and hit submit. Done in 30 seconds."

### User Mental Model

- **Current process:** Open PDF → read field → type into Merit → repeat for every field → submit in Merit
- **Expected behavior:** "Do the reading and typing part for me, but let me check before it goes in"
- **Mental model:** Smart assistant, not autonomous system. The accountant still owns the decision. The tool is a fast, accurate typist — not a replacement for judgment.

### Success Criteria

- Form appears pre-filled within 5 seconds of upload
- Accountant can verify any field by glancing at the PDF on the left
- Any field is editable with a single click
- Submit completes in under 5 seconds
- Merit invoice ID is visible immediately after submission
- The entire loop (drop → review → submit) takes under 1 minute

### UX Patterns

**All established patterns — no novel UX required:**

| Pattern | Familiarity Source | Application |
|---|---|---|
| Drag-and-drop file upload | Every modern web app | PDF drop zone |
| Split-screen source + edit | Email clients, translation tools, diff viewers | PDF left, form right |
| Pre-filled form | Autofill, saved profiles | AI-extracted fields |
| Inline editing | Spreadsheets, editable tables | Click any field to correct |
| Submit button | Universal web pattern | Single "Submit to Merit" button |

The only "novel" aspect is that AI fills the form — but from the user's perspective, it's just "the form came pre-filled." No new interaction to learn.

### Experience Mechanics

| Phase | User Action | System Response | Feedback |
|---|---|---|---|
| **Initiation** | Drags PDF onto drop zone (or clicks to browse) | Upload begins, drop zone transforms to loading state | "Extracting invoice..." with spinner |
| **Processing** | Waits (~5 seconds) | AI extracts fields, backend resolves TaxIds | Spinner continues — no user action needed |
| **Review** | Scans PDF on left, checks form on right | Split-screen appears: PDF viewer + pre-filled form | Invoice type badge ("Sales" / "Purchase") at top of form |
| **Correction** | Clicks any field and edits if needed | Field updates, totals recalculate | Required fields marked, empty required fields highlighted |
| **Submission** | Clicks "Submit to Merit" | Backend signs and sends to Merit API | Button shows loading state |
| **Confirmation** | Reads Merit invoice ID | Success message displayed, form clears after 3 seconds | "Invoice ID: ABC-12345 — saved to Merit Aktiva" |
| **Next** | Drops the next PDF | Cycle restarts | Drop zone reappears |

### Future Input Sources (v2+)

- **Google Drive picker** — select PDFs directly from Google Drive without downloading first. Natural fit for accountants who receive invoices by email and save to Drive.
- **Batch upload** — drop 5-10 PDFs at once, process sequentially with a queue indicator.

## Visual Design Foundation

### Color System

**Palette:** Tailwind CSS defaults — no custom colors needed.

| Role | Tailwind Class | Hex | Usage |
|---|---|---|---|
| Background | `gray-50` | #F9FAFB | Page background |
| Surface | `white` | #FFFFFF | Cards, panels (PDF viewer, form) |
| Primary action | `blue-600` | #2563EB | Submit button, primary links |
| Primary hover | `blue-700` | #1D4ED8 | Button hover state |
| Success | `green-600` | #16A34A | Invoice ID confirmation message |
| Error | `red-600` | #DC2626 | Error messages, required field highlights |
| Warning | `amber-500` | #F59E0B | Validation warnings (optional) |
| Text primary | `gray-900` | #111827 | Headings, field values |
| Text secondary | `gray-700` | #374151 | Body text, descriptions |
| Text muted | `gray-500` | #6B7280 | Labels, hints, placeholders |
| Borders | `gray-200` | #E5E7EB | Field borders, dividers |
| Disabled | `gray-300` | #D1D5DB | Disabled button, inactive elements |

**Design rationale:** No accent colors, no gradients, no brand colors. The palette is deliberately muted — an accounting tool should look like a well-organized spreadsheet, not a marketing page.

### Typography System

**Font family:** Tailwind's default `font-sans` (Inter / system UI font). No custom font loading — faster page load, familiar to users.

| Element | Tailwind Classes | Size | Usage |
|---|---|---|---|
| Invoice type badge | `text-lg font-semibold` | 18px | "Sales Invoice" / "Purchase Invoice" |
| Section headers | `text-base font-medium` | 16px | "Header Fields", "Line Items" |
| Field values | `text-sm` | 14px | Form input text |
| Field labels | `text-xs text-gray-500` | 12px | Labels above each input |
| Error messages | `text-sm text-red-600` | 14px | Inline validation errors |
| Success message | `text-base text-green-600 font-medium` | 16px | "Invoice ID: ABC-12345" |
| Button text | `text-sm font-medium` | 14px | "Submit to Merit" |

**No large display text.** The largest text on screen is the invoice type badge at 18px. This is a work tool, not a landing page.

### Spacing & Layout Foundation

**Base unit:** Tailwind's 4px scale.

| Spacing | Tailwind | Pixels | Usage |
|---|---|---|---|
| Tight | `gap-2`, `space-y-2` | 8px | Between fields within a group |
| Standard | `gap-4`, `space-y-4` | 16px | Between field groups |
| Comfortable | `gap-6`, `p-6` | 24px | Panel padding, split-screen gap |
| Section | `space-y-8` | 32px | Between major sections (header vs. line items) |

**Layout structure:**
- **Split-screen:** `flex` with `w-1/2` each side, `gap-6` between PDF and form
- **Minimum viewport:** ~1200px for comfortable split-screen
- **Cards:** `bg-white rounded-lg shadow-sm p-6` — subtle elevation, rounded corners
- **Content density:** Medium — enough breathing room to feel calm, tight enough to minimize scrolling

### Accessibility Considerations

- **Contrast ratios:** All text/background combinations meet WCAG AA (4.5:1 for body text, 3:1 for large text). Tailwind defaults satisfy this.
- **Focus indicators:** Tailwind's default `ring` utility provides visible focus outlines for keyboard navigation.
- **Required fields:** Marked with asterisk (*) and `text-red-600` — color is not the only indicator.
- **Error states:** Red border + text message — not color alone.
- **Font sizes:** Minimum 12px (labels), 14px for interactive elements. Readable without zooming.

## Design Direction

### Design Direction Explored

One direction explored — this app has a single correct layout driven by its workflow:

1. **Upload state:** Centered drop zone, full width, minimal text
2. **Review state:** 50/50 split-screen — PDF left, form right
3. **Success state:** Centered confirmation with Merit ID
4. **Error state:** Error banner at top of form, form data preserved

No alternative layouts were considered because the split-screen verification pattern is the only layout that supports the core experience ("glance left at PDF, check right at form").

### Chosen Direction

**Single-page state machine** with 4 visual states:

| State | Layout | Primary Element |
|---|---|---|
| Upload | Centered, single column | Drop zone |
| Extracting | Centered, single column | Loading spinner |
| Review | 50/50 split-screen | PDF viewer + editable form |
| Success/Error | Centered (success) or split-screen (error) | Confirmation or error banner |

### Design Rationale

- **No navigation needed** — one page, state transitions in place
- **Split-screen is non-negotiable** — the PDF must be visible during review for trust and verification
- **Form preserves data on error** — the accountant never loses their corrections
- **Success auto-clears** — after 3 seconds, returns to upload state for the next invoice

### HTML Mockup

Interactive mockup generated at: `ux-design-directions.html`
Shows all 4 states with Tailwind styling, realistic Estonian invoice data, and form interactions.

## User Journey Flows

### Primary Journey: Invoice Submission (Happy Path)

**Entry:** Accountant opens the app in browser → sees drop zone
**Flow:** Upload PDF → AI extracts → review split-screen → submit → see Invoice ID → next invoice

```mermaid
flowchart TD
    A[App loads] --> B[Upload State: Drop zone visible]
    B --> C{User drops/selects PDF}
    C -->|Invalid file| D[Error: wrong type or too large]
    D --> B
    C -->|Valid PDF| F[Extracting State: Spinner]
    F --> G{AI extraction succeeds?}
    G -->|No| H[Form appears empty — manual fill mode]
    H --> J
    G -->|Yes| J[Review State: Split-screen]
    J --> K[PDF left + Pre-filled form right]
    K --> M{User reviews fields}
    M -->|Edits needed| N[Click field, type correction]
    N --> M
    M -->|Add/remove row| O[Click +Add Row or ✕]
    O --> M
    M -->|All required fields filled| P[Submit button active]
    P --> Q[User clicks Submit to Merit]
    Q --> R{Merit API responds}
    R -->|Success| S[Invoice ID displayed]
    S -->|3 seconds| B
    R -->|Error| T[Error banner, form preserved]
    T --> M
```

### Error Recovery Flows

| Error | When | User Sees | Form Data | Recovery |
|---|---|---|---|---|
| File too large (>10MB) | Upload | "File too large. Maximum 10 MB." | N/A | Drop a smaller file |
| Not a PDF | Upload | "Only PDF files are accepted." | N/A | Drop a PDF |
| AI extraction fails | After upload | "Could not extract data. Fill the form manually." | Empty form appears | Manual entry, still submits to Merit |
| Merit 400 (payload error) | After submit | Readable error description | Preserved | Fix field, resubmit |
| Merit 422 (validation) | After submit | "Merit rejected: [reason]" | Preserved | Fix field, resubmit |
| Merit 429 (rate limit) | After submit | "Too many requests. Please wait." | Preserved | Wait, resubmit |
| Network timeout | After submit | "Request timed out. Please retry." | Preserved | Retry |

### Journey Patterns

**Pattern 1: Graceful degradation**
AI failure doesn't block the workflow. The form appears empty and the accountant fills it manually. The tool remains useful as a Merit API submitter even without AI.

**Pattern 2: Data preservation on error**
Every error state preserves form data. The accountant never re-enters data because of a system error. Fix and resubmit — always.

**Pattern 3: No dead ends**
Every state has a clear next action. Upload state → drop file. Review state → edit or submit. Success → auto-returns. Error → fix and retry.

### Flow Optimization Principles

1. **Minimum clicks to value:** Drop file (1 action) → review (0 actions if correct) → submit (1 click) = 2 interactions for a successful invoice
2. **No confirmation dialogs:** The review form IS the confirmation. "Are you sure?" modals waste the accountant's time.
3. **Auto-return after success:** 3-second pause to note the Invoice ID, then back to upload. No "Submit another" button cluttering the success state.
4. **Manual fallback always available:** If AI fails, the accountant can still type fields manually and submit. The tool never becomes useless.

## Component Strategy

### Design System Components

**Tailwind CSS provides all foundational elements — no additional component library needed:**

| Element | Tailwind Approach | Notes |
|---|---|---|
| Buttons | `<button>` + Tailwind classes | Primary (blue-600), disabled (gray-300) |
| Text inputs | `<input>` + border/focus ring classes | Standard form inputs |
| Labels | `<label>` + text-xs text-gray-500 | Above each input |
| Cards | `<div>` + bg-white rounded-lg shadow-sm | PDF panel, form panel |
| Layout | Flexbox utilities | Split-screen, form grid |
| Spinner | CSS animation | Extraction loading state |

### Custom Components

#### 1. Drop Zone

**Purpose:** Accept PDF file via drag-and-drop or click-to-browse
**States:**

| State | Visual | Trigger |
|---|---|---|
| Default | Dashed gray border, upload icon, "Drop invoice PDF here" | Page load / after success reset |
| Hover/dragover | Dashed blue border, blue-50 background | File dragged over zone |
| Invalid file | Red flash + error text ("Only PDF" or "Max 10 MB") | Wrong file type or size |

**Behavior:**
- Accepts only `.pdf` files, max 10 MB
- Click anywhere in zone opens file picker
- On valid drop: immediately transitions to Extracting state
- No "Upload" button — drop/select triggers automatically

#### 2. PDF Viewer

**Purpose:** Render the uploaded PDF for side-by-side verification
**Implementation:** `<iframe>` or `<embed>` with the PDF blob URL
**States:**

| State | Visual |
|---|---|
| Loading | Gray placeholder while PDF renders |
| Loaded | Full PDF visible, scrollable if multi-page |

**Behavior:**
- Renders from in-memory blob URL (PDF never stored on disk)
- Scrollable for multi-page invoices
- No download button, no toolbar — just the document
- Fixed left panel, does not resize

#### 3. Invoice Form

**Purpose:** Display and edit all extracted invoice fields
**Sections:**

| Section | Fields | Notes |
|---|---|---|
| Type badge | "Sales Invoice" or "Purchase Invoice" | Blue pill, top of form |
| Vendor/Customer | Name*, RegNo, VatRegNo, CountryCode*, Address | Grid layout, 2 columns |
| Invoice details | InvoiceNo*, DocDate*, DueDate, Currency | Grid layout, 3 columns |
| Line items | Description*, Qty, Price, VAT rate, ✕ remove | Editable table (see component 4) |
| Totals | Subtotal, VAT amount(s), Total | Right-aligned, read-only calculated |
| Submit | "Submit to Merit Aktiva" button | Full-width, disabled until valid |

**States:**

| State | Visual |
|---|---|
| Pre-filled | All AI-extracted values populated |
| Editing | Active field has blue focus ring |
| Invalid | Empty required field has red border + asterisk |
| Submitting | Button shows spinner, form disabled |

**Behavior:**
- Required fields marked with red asterisk (*)
- Submit disabled until all required fields have values
- Form adapts layout based on invoice type (Vendor fields for purchase, Customer fields for sales)
- `VatAccountable` (purchase) and `NotTDCustomer` (sales) set automatically based on extracted data

#### 4. Line Item Table

**Purpose:** Editable table of invoice rows
**Columns:** Description* | Qty | Price | VAT % | ✕

**Behavior:**
- Each cell is an inline `<input>`
- "+Add Row" link below table adds empty row
- "✕" button removes row (no confirmation)
- VAT % shows human-readable percentage, backend maps to TaxId GUID
- Minimum 1 row required

#### 5. Status Banner

**Purpose:** Display success or error feedback after submission
**Variants:**

| Variant | Visual | Content |
|---|---|---|
| Success | Green background, checkmark icon | "Invoice saved to Merit Aktiva" + Invoice/Bill ID |
| Error | Red background, alert icon | Readable error message from Merit |
| Info | Blue background, info icon | "Could not extract data. Fill the form manually." |

**Behavior:**
- Success banner auto-dismisses after 3 seconds, resets to upload state
- Error banner persists until user takes action (form stays intact below)
- Info banner persists during manual fill mode

### Component Implementation Strategy

**No component framework.** All components are vanilla HTML elements styled with Tailwind classes and wired with vanilla JavaScript event listeners.

**Why this works:**
- 5 components total — no abstraction layer needed
- Each component maps to a DOM section that shows/hides based on app state
- State management is a single variable: `appState = "upload" | "extracting" | "review" | "submitting" | "success" | "error"`
- State transitions swap CSS classes (`hidden` / visible) on the component containers

### Implementation Roadmap

**All components ship in v1 — no phasing needed.** The app is small enough that all 5 components are built together. Suggested build order:

1. **Drop Zone** — get file upload working first
2. **PDF Viewer** — render the uploaded PDF
3. **Invoice Form** — the largest component, build field-by-field
4. **Line Item Table** — dynamic rows within the form
5. **Status Banner** — success/error feedback last

## UX Consistency Patterns

### Button Hierarchy

**Only 2 button types in the entire app:**

| Button | Style | Usage |
|---|---|---|
| Primary | `bg-blue-600 text-white font-medium py-3 rounded-lg w-full` | "Submit to Merit Aktiva" — the only primary action |
| Text link | `text-blue-600 text-xs font-medium` | "+Add Row" in line items table |

**Button states:**

| State | Visual | Behavior |
|---|---|---|
| Default | Blue-600 background | Clickable |
| Hover | Blue-700 background | Cursor pointer |
| Disabled | Gray-300 background, gray-500 text | Not clickable — required fields empty |
| Loading | Blue-600 + spinner icon, text "Submitting..." | Not clickable — API call in progress |

**Rules:**
- No secondary buttons, no cancel buttons, no "back" buttons
- The submit button is always at the bottom of the form, full-width
- Never show two primary buttons on screen at the same time

### Feedback Patterns

**All feedback uses the Status Banner component. No toasts, no modals, no inline alerts elsewhere.**

| Feedback Type | Placement | Duration | Dismissal |
|---|---|---|---|
| Success | Replaces entire form — centered on page | 3 seconds, then auto-reset | Automatic |
| Error (Merit) | Top of form panel, form stays below | Persistent | User fixes issue and resubmits |
| Error (upload) | Below drop zone | 3 seconds | Automatic, drop zone stays active |
| Info (extraction fail) | Top of form panel | Persistent | User fills form manually |

**Rules:**
- Never show multiple feedback messages simultaneously
- Error messages always explain what to do next
- Success never requires user action — it just shows and resets

### Form Patterns

**Field layout:**
- Labels above inputs, never beside
- Labels are `text-xs text-gray-500`, values are `text-sm text-gray-900`
- Required fields: label ends with red asterisk `*`
- Fields grouped logically: Vendor/Customer → Invoice Details → Line Items → Totals

**Validation:**
- No real-time validation while typing — only on submit attempt
- Invalid fields: red border `border-red-500` + field stays focused
- Submit button disabled (gray) until all required fields have values
- No validation tooltips or popover messages — the red border + asterisk is sufficient

**Input behavior:**
- Click any field to edit — standard HTML input behavior
- Tab key moves to next field (natural tab order)
- No auto-formatting (no auto-adding dashes to dates, no auto-comma in numbers)
- Numbers use dot as decimal separator (Merit API requirement)

### State Transition Patterns

**The app is a state machine. Only one state is visible at a time:**

```
upload → extracting → review → submitting → success → upload
                                    ↓
                                  error → review (form preserved)
```

**Transition behavior:**
- Transitions are instant — no fade animations, no slide effects
- The previous state is fully hidden (`display: none`), not just transparent
- State transitions are triggered by user actions or API responses, never by timers (except success → upload after 3 seconds)

**Rules:**
- No loading skeletons — the form either exists or doesn't
- No progress bars — extraction is too fast (~5 seconds) to warrant a progress indicator
- The spinner is sufficient for both extraction and submission loading states

## Responsive Design & Accessibility

### Responsive Strategy

**Desktop-only. No responsive design needed.**

This is an internal tool used by one accountant on a desktop computer. No mobile or tablet support is planned for v1 or v2.

- **Minimum viewport:** 1200px wide (for comfortable split-screen)
- **If window is narrower than 1200px:** The split-screen still renders but panels may be tighter. No layout collapse to single-column — the split-screen is essential to the workflow.
- **No mobile breakpoints, no tablet breakpoints, no hamburger menus.**

### Breakpoint Strategy

**None.** Single fixed desktop layout.

If the browser window is too narrow for the split-screen, the user resizes their browser. This is acceptable for a single-user internal tool.

### Accessibility Strategy

**WCAG Level A (basic) — pragmatic minimum for a single-user internal tool.**

| Requirement | Implementation | Status |
|---|---|---|
| Color contrast | Tailwind defaults meet 4.5:1 ratio | Covered |
| Keyboard navigation | Standard HTML tab order, focus rings | Covered |
| Form labels | Every input has a `<label>` element | Required |
| Required field indication | Asterisk (*) — not color alone | Covered |
| Error messages | Text description, not just color | Covered |
| Focus indicators | Tailwind `ring` utility on focus | Covered |
| Semantic HTML | `<form>`, `<table>`, `<button>`, `<input>` — no `<div>` buttons | Required |
| Screen reader | Not a priority for v1 (single known user, no visual impairment) | Deferred |
| ARIA labels | Basic ARIA on dynamic content (loading state, error banners) | Required |

**Rationale:** Full WCAG AA compliance would be overengineering for a single-user internal tool. The basic accessibility requirements above ensure the app is usable with keyboard and meets minimum contrast standards. If the user base ever expands, accessibility should be revisited.

### Testing Strategy

**Browser testing:**
- Chrome (primary — accountant's likely browser)
- Firefox
- Safari

**No device testing needed** — desktop only.

**Accessibility testing:**
- Manual keyboard-only navigation test (can you complete the full workflow without a mouse?)
- Contrast check using browser dev tools
- No screen reader testing in v1

### Implementation Guidelines

**For the developer:**
- Use semantic HTML elements (`<form>`, `<label>`, `<button>`, `<table>`) — no `<div>` soup
- Every `<input>` must have a corresponding `<label>` with `for` attribute
- The submit button must be a `<button type="submit">`, not a `<div>` with a click handler
- Use `aria-live="polite"` on the status banner container so dynamic messages are announced
- Use `aria-busy="true"` on the form during the extracting/submitting states
- Tab order should flow naturally: vendor fields → invoice details → line items → submit button
