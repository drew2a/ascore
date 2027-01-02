import Mathlib

/-!
# A model of the cost of changing a program

A program is a finite set of units, some of which import others. A change starts in one unit, its
origin, and may force edits in other units. This file defines the expected cost of a change.
-/

open scoped BigOperators

/-- A program together with the probabilities and costs that describe how it changes. -/
structure Model (U : Type*) [Fintype U] where
  /-- `imports v u` reads "`v` imports `u`". -/
  imports : U → U → Prop
  /-- `p v u`, written p(v|u), is the probability that a change with origin `u` forces an edit
  of `v`. -/
  p : U → U → ℝ
  /-- `π u` is the probability that a change has origin `u`. -/
  π : U → ℝ
  /-- The cost of reading a unit. -/
  r : U → ℝ
  /-- The cost of editing a unit. -/
  e : U → ℝ
  /-- The cost of missing a forced edit. -/
  ℓ : ℝ
  /-- The probability of missing a forced edit of a unit that reaches the origin. -/
  m0 : ℝ
  /-- The probability of missing a forced edit of a unit that does not reach the origin. -/
  m1 : ℝ
  p_nonneg : ∀ v u, 0 ≤ p v u
  p_le_one : ∀ v u, p v u ≤ 1
  p_self : ∀ u, p u u = 1
  π_nonneg : ∀ u, 0 ≤ π u
  π_sum : ∑ u, π u = 1
  r_nonneg : ∀ u, 0 ≤ r u
  e_nonneg : ∀ u, 0 ≤ e u
  ℓ_nonneg : 0 ≤ ℓ
  m0_nonneg : 0 ≤ m0
  m0_le_m1 : m0 ≤ m1

namespace Model

variable {U V : Type*} [Fintype U] [Fintype V]

/-- `M.Reaches v u`: there is a chain of imports, possibly empty, that leads from `v` to `u`. -/
def Reaches (M : Model U) : U → U → Prop := Relation.ReflTransGen M.imports

open Classical in
/-- R(u): the units from which `u` can be reached along imports, `u` included. -/
noncomputable def R (M : Model U) (u : U) : Finset U := {v | M.Reaches v u}

open Classical in
/-- D(v): the units that `v` reaches along imports, `v` included. -/
noncomputable def D (M : Model U) (v : U) : Finset U := {u | M.Reaches v u}

open Classical in
/-- H(u): the units that a change of `u` may force to be edited although they do not reach `u`. -/
noncomputable def H (M : Model U) (u : U) : Finset U := {v | v ∉ M.R u ∧ 0 < M.p v u}

/-- Assumption S: a change forces edits only in units that reach its origin. -/
def S (M : Model U) : Prop := ∀ u v, 0 < M.p v u → v ∈ M.R u

open Classical in
/-- m(v|u): the probability of missing a forced edit of `v` when the origin is `u`. -/
noncomputable def m (M : Model U) (v u : U) : ℝ := if v ∈ M.R u then M.m0 else M.m1

/-- The reading term of C(u). -/
noncomputable def reading (M : Model U) (u : U) : ℝ := ∑ v ∈ M.R u, M.r v

/-- The editing term of C(u). -/
noncomputable def editing (M : Model U) (u : U) : ℝ := ∑ v, M.p v u * M.e v

/-- The error term of C(u). -/
noncomputable def error (M : Model U) (u : U) : ℝ := M.ℓ * ∑ v, M.p v u * M.m v u

/-- C(u): the cost of a change with origin `u`. -/
noncomputable def C (M : Model U) (u : U) : ℝ := M.reading u + M.editing u + M.error u

/-- Q: the expected cost of a change. -/
noncomputable def Q (M : Model U) : ℝ := ∑ u, M.π u * M.C u

/-- Propagation cost: the share of ordered pairs of distinct units in which the first reaches the
second. -/
noncomputable def PC (M : Model U) : ℝ :=
  (∑ v, (((M.D v).card : ℝ) - 1)) / ((Fintype.card U : ℝ) * ((Fintype.card U : ℝ) - 1))

/-- The same program with one more import, of `b` by `a`. -/
def addImport (M : Model U) (a b : U) : Model U :=
  { M with imports := fun v u => M.imports v u ∨ (v = a ∧ u = b) }

/-- The same program with its units renamed along `σ`. -/
def transport (M : Model U) (σ : U ≃ V) : Model V where
  imports v u := M.imports (σ.symm v) (σ.symm u)
  p v u := M.p (σ.symm v) (σ.symm u)
  π u := M.π (σ.symm u)
  r u := M.r (σ.symm u)
  e u := M.e (σ.symm u)
  ℓ := M.ℓ
  m0 := M.m0
  m1 := M.m1
  p_nonneg _ _ := M.p_nonneg _ _
  p_le_one _ _ := M.p_le_one _ _
  p_self _ := M.p_self _
  π_nonneg _ := M.π_nonneg _
  π_sum := (Equiv.sum_comp σ.symm M.π).trans M.π_sum
  r_nonneg _ := M.r_nonneg _
  e_nonneg _ := M.e_nonneg _
  ℓ_nonneg := M.ℓ_nonneg
  m0_nonneg := M.m0_nonneg
  m0_le_m1 := M.m0_le_m1

/-- Two programs side by side, with no imports and no forced edits between them. A change starts in
the first with probability `α` and in the second with probability `1 - α`. The error constants are
those of `A`; the union is meant for two programs that share them. -/
def union (A : Model U) (B : Model V) (α : ℝ) (h0 : 0 ≤ α) (h1 : α ≤ 1) : Model (U ⊕ V) where
  imports
    | .inl v, .inl u => A.imports v u
    | .inr v, .inr u => B.imports v u
    | _, _ => False
  p
    | .inl v, .inl u => A.p v u
    | .inr v, .inr u => B.p v u
    | _, _ => 0
  π
    | .inl u => α * A.π u
    | .inr u => (1 - α) * B.π u
  r := Sum.elim A.r B.r
  e := Sum.elim A.e B.e
  ℓ := A.ℓ
  m0 := A.m0
  m1 := A.m1
  p_nonneg := by rintro (v | v) (u | u) <;> simp [A.p_nonneg, B.p_nonneg]
  p_le_one := by rintro (v | v) (u | u) <;> simp [A.p_le_one, B.p_le_one]
  p_self := by rintro (u | u) <;> simp [A.p_self, B.p_self]
  π_nonneg := by
    rintro (u | u)
    · exact mul_nonneg h0 (A.π_nonneg u)
    · exact mul_nonneg (sub_nonneg.2 h1) (B.π_nonneg u)
  π_sum := by simp [Fintype.sum_sum_type, ← Finset.mul_sum, A.π_sum, B.π_sum]
  r_nonneg := by rintro (u | u) <;> simp [A.r_nonneg, B.r_nonneg]
  e_nonneg := by rintro (u | u) <;> simp [A.e_nonneg, B.e_nonneg]
  ℓ_nonneg := A.ℓ_nonneg
  m0_nonneg := A.m0_nonneg
  m0_le_m1 := A.m0_le_m1

end Model
