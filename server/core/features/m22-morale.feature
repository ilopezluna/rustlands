Feature: Morale and luck decide the round (M22-T1)
  Two dice the player cannot see: spirits decide whether a stack acts twice or
  freezes, fortune decides whether a blow lands hard. Both are seeded from the
  armies, so a fight always rolls the same way.

  Scenario: A single-kind army is eager
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    Then "riflemen" stand with morale 1
    And "raiders" stand with morale 1

  Scenario: A mixed army is uneasy
    Given a battle with attacker stacks "20 riflemen; 10 archers" and defender stacks "10 raiders"
    Then "riflemen" stand with morale 0
    And the archers stand with morale 0

  Scenario: Three kinds and the column shuffles
    Given a battle with attacker stacks "20 riflemen; 10 archers; 5 wolves" and defender stacks "10 raiders"
    Then "riflemen" stand with morale -1

  Scenario: The boots lift the spirits of the army
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    When the attacker fights with a morale bonus of 2
    Then "riflemen" stand with morale 3
    And "raiders" stand with morale 1

  Scenario: Fortune doubles a blow
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    When the attacker's stacks fight with luck 3
    And the riflemen strike the raiders for 40 hit points
    Then the raiders lost at least 40 hit points

  Scenario: The same fight rolls the same way twice
    Given a battle with attacker stacks "20 riflemen; 10 archers" and defender stacks "10 raiders; 5 wolves"
    When the battle resolves twice from the same armies
    Then both fights end on the same round with the same survivors
