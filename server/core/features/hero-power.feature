Feature: Hero stats empower their stacks
  M17-T1: a hero carries four primary stats - attack, defense, power, knowledge -
  seeded at 0/0/1/1 for our faction (a plain hero leaves the unit's own numbers
  untouched, so the level-1 baseline stays exactly what M2 pinned). Attack adds
  to EVERY friendly stack's attack, defense to its defense, power scales the
  hero's spell damage and knowledge caps its spell points. A level-up raises
  attack and defense by one each (the choice arrives in M17-T2).

  The frozen strike numbers below come from the engine probe, not hand arithmetic.

  Scenario: A plain hero leaves the coeff at the unit's own stats
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    When the riflemen strike at (1,5)
    Then the raiders stand on 58 hp

  Scenario: Hero attack raises the striking stack's damage
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker hero stands on 2 attack, 0 defense and 1 power
    When the riflemen strike at (1,5)
    Then the raiders stand on 54 hp

  Scenario: Hero defense shields the stack that takes the blow
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the defender hero stands on 0 attack, 2 defense and 1 power
    When the riflemen strike at (1,5)
    Then the raiders stand on 61 hp

  Scenario: Leveling up raises attack and defense by one each
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 is on 45 XP
    When the aftermath awards player 1's hero for 100 dead hit points
    Then "Ash" stands on 1 attack and 1 defense

  Scenario: A side beyond 0/1 is not a battle side
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    When the attacker's stats are set on side 2
    Then the stat seeding is rejected with InvalidSide
