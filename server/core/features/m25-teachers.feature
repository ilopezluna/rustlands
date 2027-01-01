Feature: The map teaches (M25-T1)
  A learning stone pays a thousand points where it lies, once per seat, and the
  walk carries on. An arena stops the hero and asks which stat to sharpen.

  Scenario: A learning stone pays once
    Given a 36x36 square-tile map
    And a learning stone on (1,1)
    And hero "Ash" of player 1 at (1,0) with 1500 movement points
    When "Ash" moves to (1,1)
    Then "Ash" is on 1000 XP
    When player 1 walks away from (1,1) and back
    Then "Ash" is on 1000 XP

  Scenario: The stone's xp is enough to offer a level
    Given a 36x36 square-tile map
    And a learning stone on (1,1)
    And hero "Ash" of player 1 at (1,0) with 1500 movement points
    When "Ash" moves to (1,1)
    Then "Ash" has a pending level-up with 2 options

  Scenario: An arena asks before it pays
    Given a 36x36 square-tile map
    And an arena on (2,2)
    And hero "Ash" of player 1 at (2,1) with 1500 movement points
    When "Ash" moves to (2,2)
    Then the arena asks player 1 for a stat
    And "Ash" is at (2,2)
    When player 1 picks attack at the arena
    Then player 1's hero fights with 2 attack
    And the arena asks nobody anything

  Scenario: Each seat drinks once
    Given a 36x36 square-tile map
    And a learning stone on (1,1)
    And hero "Ash" of player 1 at (1,0) with 1500 movement points
    And hero "Bolt" of player 2 at (1,2) with 1500 movement points
    When "Ash" moves to (1,1)
    # Ash steps off so Bolt is not walking into a hero fight.
    And "Ash" moves to (1,0)
    And the turn passes to the other seat
    And "Bolt" moves to (1,1)
    Then "Bolt" is on 1000 XP
