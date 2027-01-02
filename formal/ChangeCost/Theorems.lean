import ChangeCost.Defs

/-!
# Properties of the expected cost of a change

The definitions are in `ChangeCost.Defs`.
-/

namespace Model

variable {U V : Type*} [Fintype U] [Fintype V]

lemma mem_R (M : Model U) {u v : U} : v ∈ M.R u ↔ M.Reaches v u := by simp [R]

lemma mem_D (M : Model U) {u v : U} : u ∈ M.D v ↔ M.Reaches v u := by simp [D]

lemma self_mem_R (M : Model U) (u : U) : u ∈ M.R u := M.mem_R.2 .refl

/-- T1. If changes force edits only in units that reach the origin, reading and editing cost one
each and errors cost nothing, then a change costs at least 2 and at most twice the number of units
that reach its origin, and that number is at most the number of all units. -/
theorem T1_bounds (M : Model U) (hS : M.S) (hr : ∀ u, M.r u = 1) (he : ∀ u, M.e u = 1)
    (hℓ : M.ℓ = 0) (u : U) :
    2 ≤ M.C u ∧ M.C u ≤ 2 * ((M.R u).card : ℝ) ∧ (M.R u).card ≤ Fintype.card U := by
  have hC : M.C u = (M.R u).card + ∑ v, M.p v u := by
    simp [C, reading, editing, error, hr, he, hℓ]
  have h1 : (1 : ℝ) ≤ (M.R u).card := by
    exact_mod_cast Finset.card_pos.2 ⟨u, M.self_mem_R u⟩
  have h2 : 1 ≤ ∑ v, M.p v u := by
    rw [← M.p_self u]
    exact Finset.single_le_sum (f := fun v => M.p v u) (fun v _ => M.p_nonneg v u)
      (Finset.mem_univ u)
  have h3 : ∑ v, M.p v u ≤ (M.R u).card := by
    rw [← Finset.sum_subset (Finset.subset_univ (M.R u))
      (fun v _ hv => le_antisymm (not_lt.1 fun h => hv (hS u v h)) (M.p_nonneg v u))]
    simpa using Finset.sum_le_sum fun v (_ : v ∈ M.R u) => M.p_le_one v u
  exact ⟨by linarith, by linarith, Finset.card_le_univ _⟩

/-- T2. If every import of `M` is also an import of `M'`, then every unit is reached from at least
the same units in `M'`, and with equal reading costs and origin probabilities the expected reading
cost in `M'` is no smaller. -/
theorem T2_reading_mono (M M' : Model U) (himp : ∀ v u, M.imports v u → M'.imports v u)
    (hr : M'.r = M.r) (hπ : M'.π = M.π) :
    (∀ u, M.R u ⊆ M'.R u) ∧
      ∑ u, M.π u * ∑ v ∈ M.R u, M.r v ≤ ∑ u, M'.π u * ∑ v ∈ M'.R u, M'.r v := by
  have hR : ∀ u, M.R u ⊆ M'.R u := fun u v hv =>
    M'.mem_R.2 (Relation.ReflTransGen.mono himp _ _ (M.mem_R.1 hv))
  refine ⟨hR, ?_⟩
  rw [hr, hπ]
  exact Finset.sum_le_sum fun u _ => mul_le_mul_of_nonneg_left
    (Finset.sum_le_sum_of_subset_of_nonneg (hR u) fun v _ _ => M.r_nonneg v) (M.π_nonneg u)

/-- A program of two units without imports in which every change forces an edit of both units
and always starts in unit 0. Reading a unit costs 1, editing is free, a missed edit costs 2, and a
forced edit is missed exactly when the edited unit does not reach the origin. The cost is 3; once
unit 1 imports unit 0 it is 2. -/
def hiddenPair : Model (Fin 2) where
  imports _ _ := False
  p _ _ := 1
  π u := if u = 0 then 1 else 0
  r _ := 1
  e _ := 0
  ℓ := 2
  m0 := 0
  m1 := 1
  p_nonneg _ _ := by norm_num
  p_le_one _ _ := le_rfl
  p_self _ := rfl
  π_nonneg u := by split_ifs <;> norm_num
  π_sum := by simp
  r_nonneg _ := by norm_num
  e_nonneg _ := le_rfl
  ℓ_nonneg := by norm_num
  m0_nonneg := le_rfl
  m0_le_m1 := by norm_num

/-- T2b. The whole expected cost is not monotone in imports: there is a program of two units in
which one more import, with everything else unchanged, makes the expected cost strictly smaller. -/
theorem T2b_Q_not_mono :
    ∃ (M : Model (Fin 2)) (a b : Fin 2), ¬ M.imports a b ∧ (M.addImport a b).Q < M.Q := by
  refine ⟨hiddenPair, 1, 0, id, ?_⟩
  have h00 := hiddenPair.self_mem_R 0
  have h10 : (1 : Fin 2) ∉ hiddenPair.R 0 := by
    rw [mem_R]
    intro h
    rcases Relation.ReflTransGen.cases_head h with h | ⟨_, h, _⟩
    · exact absurd h (by decide)
    · exact h
  have h00' := (hiddenPair.addImport 1 0).self_mem_R 0
  have h10' : (1 : Fin 2) ∈ (hiddenPair.addImport 1 0).R 0 :=
    (mem_R _).2 (.single (Or.inr ⟨rfl, rfl⟩))
  have hR : hiddenPair.R 0 = {0} := by
    ext v; fin_cases v <;> simp [h00, h10]
  have hR' : (hiddenPair.addImport 1 0).R 0 = {0, 1} := by
    ext v; fin_cases v <;> simp [h00', h10']
  simp only [Q, C, reading, editing, error, m, Fin.sum_univ_two, hR, hR']
  norm_num [hiddenPair, addImport]

lemma union_reaches_inl (A : Model U) (B : Model V) {α : ℝ} (h0 : 0 ≤ α) (h1 : α ≤ 1)
    (x : U ⊕ V) (u : U) :
    (A.union B α h0 h1).Reaches x (.inl u) ↔ ∃ v, x = .inl v ∧ A.Reaches v u := by
  constructor
  · intro h
    induction h using Relation.ReflTransGen.head_induction_on with
    | refl => exact ⟨u, rfl, .refl⟩
    | head hxy _ ih =>
      obtain ⟨w, rfl, hw⟩ := ih
      rename_i x _
      cases x with
      | inl v => exact ⟨v, rfl, .head hxy hw⟩
      | inr v => exact hxy.elim
  · rintro ⟨v, rfl, h⟩
    exact Relation.ReflTransGen.lift Sum.inl (fun _ _ h => h) _ _ h

lemma union_reaches_inr (A : Model U) (B : Model V) {α : ℝ} (h0 : 0 ≤ α) (h1 : α ≤ 1)
    (x : U ⊕ V) (u : V) :
    (A.union B α h0 h1).Reaches x (.inr u) ↔ ∃ v, x = .inr v ∧ B.Reaches v u := by
  constructor
  · intro h
    induction h using Relation.ReflTransGen.head_induction_on with
    | refl => exact ⟨u, rfl, .refl⟩
    | head hxy _ ih =>
      obtain ⟨w, rfl, hw⟩ := ih
      rename_i x _
      cases x with
      | inl v => exact hxy.elim
      | inr v => exact ⟨v, rfl, .head hxy hw⟩
  · rintro ⟨v, rfl, h⟩
    exact Relation.ReflTransGen.lift Sum.inr (fun _ _ h => h) _ _ h

lemma m_congr {M : Model U} {N : Model V} {v u : U} {v' u' : V}
    (h : v ∈ M.R u ↔ v' ∈ N.R u') (h0 : M.m0 = N.m0) (h1 : M.m1 = N.m1) :
    M.m v u = N.m v' u' := by
  by_cases hv : v ∈ M.R u
  · simp [m, hv, h.1 hv, h0]
  · simp [m, hv, mt h.2 hv, h1]

/-- T3. The expected cost of two programs side by side that share the error constants is the
mixture of their expected costs, weighted by how often a change starts in each. -/
theorem T3_union (A : Model U) (B : Model V) (hℓ : B.ℓ = A.ℓ) (hm0 : B.m0 = A.m0)
    (hm1 : B.m1 = A.m1) (α : ℝ) (h0 : 0 ≤ α) (h1 : α ≤ 1) :
    (A.union B α h0 h1).Q = α * A.Q + (1 - α) * B.Q := by
  have hl : ∀ u, (A.union B α h0 h1).C (.inl u) = A.C u := fun u => by
    have hR : (A.union B α h0 h1).R (.inl u) = (A.R u).map .inl := by
      ext x
      simp only [mem_R, union_reaches_inl, Finset.mem_map, Function.Embedding.inl_apply]
      exact ⟨fun ⟨v, hx, h⟩ => ⟨v, h, hx.symm⟩, fun ⟨v, h, hx⟩ => ⟨v, hx.symm, h⟩⟩
    have hm : ∀ v, (A.union B α h0 h1).m (.inl v) (.inl u) = A.m v u := fun v =>
      m_congr (by simp [hR]) rfl rfl
    simp only [C, reading, editing, error, hR, Finset.sum_map, Fintype.sum_sum_type, hm]
    simp [union]
  have hr : ∀ u, (A.union B α h0 h1).C (.inr u) = B.C u := fun u => by
    have hR : (A.union B α h0 h1).R (.inr u) = (B.R u).map .inr := by
      ext x
      simp only [mem_R, union_reaches_inr, Finset.mem_map, Function.Embedding.inr_apply]
      exact ⟨fun ⟨v, hx, h⟩ => ⟨v, h, hx.symm⟩, fun ⟨v, h, hx⟩ => ⟨v, hx.symm, h⟩⟩
    have hm : ∀ v, (A.union B α h0 h1).m (.inr v) (.inr u) = B.m v u := fun v =>
      m_congr (by simp [hR]) hm0.symm hm1.symm
    simp only [C, reading, editing, error, hR, Finset.sum_map, Fintype.sum_sum_type, hm]
    simp [union, hℓ]
  simp only [Q, Fintype.sum_sum_type, hl, hr, Finset.mul_sum]
  simp [union, mul_assoc]

lemma transport_reaches (M : Model U) (σ : U ≃ V) (v u : U) :
    (M.transport σ).Reaches (σ v) (σ u) ↔ M.Reaches v u := by
  constructor
  · intro h
    simpa [Function.onFun, Reaches] using
      Relation.ReflTransGen.lift (p := M.imports) σ.symm (fun _ _ h => h) _ _ h
  · exact Relation.ReflTransGen.lift σ
      (fun a b h => by simpa [transport, Function.onFun] using h) _ _

/-- T4. Renaming the units does not change the expected cost. -/
theorem T4_rename (M : Model U) (σ : U ≃ V) : (M.transport σ).Q = M.Q := by
  have hC : ∀ u, (M.transport σ).C (σ u) = M.C u := fun u => by
    have hR : (M.transport σ).R (σ u) = (M.R u).map σ.toEmbedding := by
      ext x
      obtain ⟨v, rfl⟩ := σ.surjective x
      simp [mem_R, transport_reaches]
    have hm : ∀ v, (M.transport σ).m (σ v) (σ u) = M.m v u := fun v =>
      m_congr (by simp [hR]) rfl rfl
    simp only [C, reading, editing, error, hR, Finset.sum_map, ← Equiv.sum_comp σ, hm]
    simp [transport]
  simp only [Q, ← Equiv.sum_comp σ, hC]
  simp [transport]

/-- T5 (a). When every unit is equally likely to be the origin, reading costs one and nothing else
costs anything, the expected cost is the average number of units that reach a unit. -/
theorem T5a_average_reach (M : Model U) (hπ : ∀ u, M.π u = 1 / (Fintype.card U : ℝ))
    (hr : ∀ u, M.r u = 1) (he : ∀ u, M.e u = 0) (hℓ : M.ℓ = 0) :
    M.Q = 1 / (Fintype.card U : ℝ) * ∑ u, ((M.R u).card : ℝ) := by
  simp [Q, C, reading, editing, error, hπ, hr, he, hℓ, Finset.mul_sum]

/-- T5 (b). Counting, over all units, the units that reach each one gives the same total as
counting the units that each one reaches. -/
theorem T5b_double_count (M : Model U) : ∑ u, (M.R u).card = ∑ v, (M.D v).card := by
  simp only [R, D, Finset.card_filter]
  exact Finset.sum_comm

/-- T5 (c). Under the conditions of (a) and with at least two units, the expected cost is
`1 + (n - 1) * PC`, where `n` is the number of units and `PC` is the propagation cost. -/
theorem T5c_propagation_cost (M : Model U) (hn : 2 ≤ Fintype.card U)
    (hπ : ∀ u, M.π u = 1 / (Fintype.card U : ℝ)) (hr : ∀ u, M.r u = 1) (he : ∀ u, M.e u = 0)
    (hℓ : M.ℓ = 0) : M.Q = 1 + ((Fintype.card U : ℝ) - 1) * M.PC := by
  have hn' : (2 : ℝ) ≤ Fintype.card U := by exact_mod_cast hn
  have h0 : (Fintype.card U : ℝ) ≠ 0 := by linarith
  have h1 : (Fintype.card U : ℝ) - 1 ≠ 0 := by linarith
  have hb : ∑ u, ((M.R u).card : ℝ) = ∑ v, ((M.D v).card : ℝ) := by
    exact_mod_cast M.T5b_double_count
  rw [M.T5a_average_reach hπ hr he hℓ, hb, PC, Finset.sum_sub_distrib]
  simp only [Finset.sum_const, Finset.card_univ, nsmul_eq_mul, mul_one]
  field_simp
  ring

/-- T6, first part. Two units that reach each other are reached from the same units. -/
theorem T6_cycle_same_reach (M : Model U) {u u' : U} (h : M.Reaches u u') (h' : M.Reaches u' u) :
    M.R u = M.R u' := by
  ext v
  simp only [mem_R]
  exact ⟨fun hv => hv.trans h, fun hv => hv.trans h'⟩

/-- T6, second part. If the units of `K` all reach each other, then a change of any one of them
requires reading at least the whole of `K`. -/
theorem T6_cycle_reading (M : Model U) (K : Finset U)
    (hK : ∀ a ∈ K, ∀ b ∈ K, M.Reaches a b) {u : U} (hu : u ∈ K) :
    K ⊆ M.R u ∧ ∑ v ∈ K, M.r v ≤ M.reading u := by
  have h : K ⊆ M.R u := fun v hv => M.mem_R.2 (hK v hv u hu)
  exact ⟨h, Finset.sum_le_sum_of_subset_of_nonneg h fun v _ _ => M.r_nonneg v⟩

/-- T7. The expected cost of errors is what it would be if every forced edit were in a unit that
reaches the origin, plus a surcharge for the forced edits in hidden units. -/
theorem T7_hidden_coupling (M : Model U) :
    M.ℓ * ∑ u, M.π u * ∑ v, M.p v u * M.m v u =
      M.ℓ * M.m0 * ∑ u, M.π u * ∑ v, M.p v u +
        M.ℓ * (M.m1 - M.m0) * ∑ u, M.π u * ∑ v ∈ M.H u, M.p v u := by
  classical
  have h : ∀ u, ∑ v, M.p v u * M.m v u =
      M.m0 * ∑ v, M.p v u + (M.m1 - M.m0) * ∑ v ∈ M.H u, M.p v u := fun u => by
    rw [H, Finset.sum_filter, Finset.mul_sum, Finset.mul_sum, ← Finset.sum_add_distrib]
    refine Finset.sum_congr rfl fun v _ => ?_
    by_cases hv : v ∈ M.R u
    · simp [m, hv, mul_comm]
    · rcases (M.p_nonneg v u).eq_or_lt with hp | hp
      · simp [← hp]
      · simp only [m, hv, hp, not_false_eq_true, and_self, ite_true, ite_false]
        ring
  simp only [h, Finset.mul_sum, ← Finset.sum_add_distrib]
  refine Finset.sum_congr rfl fun u _ => ?_
  simp only [mul_add, Finset.mul_sum]
  congr 1 <;> exact Finset.sum_congr rfl fun v _ => by ring

end Model

#print axioms Model.T1_bounds
#print axioms Model.T2_reading_mono
#print axioms Model.T2b_Q_not_mono
#print axioms Model.T3_union
#print axioms Model.T4_rename
#print axioms Model.T5a_average_reach
#print axioms Model.T5b_double_count
#print axioms Model.T5c_propagation_cost
#print axioms Model.T6_cycle_same_reach
#print axioms Model.T6_cycle_reading
#print axioms Model.T7_hidden_coupling
