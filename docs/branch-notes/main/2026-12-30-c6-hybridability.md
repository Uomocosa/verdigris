## 2026-12-30 (c6-hybridability: activating an ability asks which colour pays each hybrid symbol)

### Agreed with the user

- Brief `brief-hybridability.md` (epic c6): abilities use the same hybrid announcement as
  spells (`ManaPool::hybrid_color_question`), no second mechanism; the ignored Parapet
  Watchers test goes green.

### Changed

- `r601_2h_pay.rs`: `ask_for_hybrid_colours` no longer skips abilities; `# Notes` corrected
  (abilities announced the same way, special actions that pay synchronously stay as they
  are, with the reason). The known-bug test is un-ignored and extended in place (chosen
  colour spent, other stays, +0/+1), plus a new test: with only white in the pool nothing
  is asked.
- `r602_2_activate_ability.rs`: an ability object now carries
  `CastingStage::AwaitingPayment` from announcement until its cost is paid; the
  tap-others, return-to-hand and materials answers leave it at `AwaitingPayment` instead
  of clearing the stage, so the hybrid announcement, the 601.2g window and payment treat
  an ability as the spell process treats a spell. `Did<Activate>` is still written only
  when the cost is paid.

### Touched outside the home area

- `r601_2i_cast_triggers.rs`: one `# Notes` sentence corrected — a stage removal on an
  `AbilityOnStack` object at payment is not becoming cast (the exclusion itself is
  unchanged).

### Heads-up for other branches

- Every activated ability on the stack now carries a `CastingStage` until paid.
  Readers that key on a specific stage are unaffected; `r601_2i` already excludes
  `AbilityOnStack`, and `r119_4`'s Phyrexian announcement still requires a card
  definition and owner, so an ability's Phyrexian cost is still not announced.
