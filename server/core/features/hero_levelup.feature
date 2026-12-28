Feature: A level-up offers two stats and waits for the pick (M17-T2)
  HoMM3 asks; it does not hand out a stat on its own. Crossing a threshold
  queues an offer of two DISTINCT primary stats, drawn deterministically from
  the hero's own identity, so the same hero always sees the same pair. The level
  goes up at the moment of the threshold; the stat only lands on the pick. An
  offer the player leaves unanswered when its turn ends resolves with its first
  option - the game never blocks on a decision.

  Scenario: A level-up asks before it grants
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 is on 45 XP
    When the aftermath awards player 1's hero for 100 dead hit points
    Then "Ash" reads level 2 on 55 XP
    And "Ash" has a pending level-up with 2 options
    And "Ash" still stands on 0 attack and 0 defense

  Scenario: The same hero always sees the same pair
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 is on 45 XP
    When the aftermath awards player 1's hero for 100 dead hit points
    Then "Ash"'s pending options read "power" and "defense"

  Scenario: Picking an option grants it and clears the offer
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 has a pending level-up offering attack and defense
    When player 1 picks option 0
    Then "Ash" stands on 1 attack and 0 defense
    And "Ash" has no pending level-up
    And the level-up event grants "attack"

  Scenario: The second option is the other stat
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 has a pending level-up offering attack and defense
    When player 1 picks option 1
    Then "Ash" stands on 0 attack and 1 defense

  Scenario: A settled offer cannot be picked twice
    Given a 36x36 square-tile map
    When player 1 picks option 0
    Then the pick is rejected with NoPendingLevelUp

  Scenario: A pick outside the two options is refused
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 has a pending level-up offering attack and defense
    When player 1 picks option 2
    Then the pick is rejected with BadPick

  Scenario: An unanswered offer resolves with its first option at turn's end
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 has a pending level-up offering attack and defense
    When both players end their turns
    Then "Ash" stands on 1 attack and 0 defense
    And "Ash" has no pending level-up

  Scenario: The bot answers its own offer before it moves
    Given a 36x36 square-tile map
    Given it is player 2's turn
    Given hero "Bolt" of player 2 has a pending level-up offering power and attack
    When the bot plays player 2's turn
    Then "Bolt" has no pending level-up
    And "Bolt" stands on 1 attack and 0 defense

  Scenario: A skill joins the offer once the draw asks for one
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 is on 65 XP
    When the aftermath awards player 1's hero for 100 dead hit points
    Then "Ash"'s pending options read "power" and the skill pathfinding at rank 1

  Scenario: Picking a skill raises its rank and leaves the stats alone
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 has logistics rank 1
    Given hero "Ash" of player 1 has a pending level-up offering attack and the skill logistics at rank 2
    When player 1 picks option 1
    Then "Ash" has logistics at rank 2
    And "Ash" still stands on 0 attack and 0 defense

  Scenario: A maxed skill never comes back into the pool
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 has every skill at rank 3
    Given hero "Ash" of player 1 is on 65 XP
    When the aftermath awards player 1's hero for 100 dead hit points
    Then "Ash"'s pending options are both stats
