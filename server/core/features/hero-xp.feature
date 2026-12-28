Feature: Heroes earn XP and level up
  XP: one point per 10 hit points the loser deployed; cumulative level
  thresholds at 50, 150, 300 (50 x triangular). Leveling up grants +1 attack
  and +1 defense to the hero's own stats (M17-T1; the player picks the stat in
  M17-T2).

  Scenario: Small awards accumulate without leveling
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 is on 35 XP
    When the aftermath awards player 1's hero for 100 dead hit points
    Then "Ash" reads level 1 on 45 XP

  Scenario: Crossing the first threshold levels the hero up
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 is on 45 XP
    When the aftermath awards player 1's hero for 100 dead hit points
    Then "Ash" reads level 2 on 55 XP
    And the level-up event names "Ash" at level 2
    And "Ash" has a pending level-up with 2 options

  Scenario: A side beyond 0/1 is not a battle side
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    When the attacker's stats are set on side 2
    Then the stat seeding is rejected with InvalidSide
