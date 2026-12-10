import Lean

namespace Companion

macro "twiceOnce[" value:term "]" : term =>
  `(let held := $value; held + held)

example (held : Nat) : twiceOnce[held + 1] = (held + 1) + (held + 1) := rfl
example (held : Int) : twiceOnce[twiceOnce[held - 1]] =
    ((held - 1) + (held - 1)) + ((held - 1) + (held - 1)) := rfl

example : twiceOnce[(5 : Nat)] = 10 := rfl
example : twiceOnce[(-3 : Int)] = -6 := rfl
example : (let held : Int := 4; twiceOnce[twiceOnce[held + 1]]) = 20 := rfl

#eval (let held : Int := 4; twiceOnce[twiceOnce[held + 1]])

end Companion
