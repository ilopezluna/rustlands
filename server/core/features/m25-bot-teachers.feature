Feature: The bot drinks from the stone (M25-T3)
  The greedy ladder treats a learning stone as a pickup and a guarded dwelling
  as a fight worth taking — both are worth more than nothing.

  Background:
    Given a 36x36 square-tile map
    And it is player 2's turn

  Scenario: The stone is worth a detour
    Given player 1's town stands at (30,30)
    And hero "Bolt" of player 2 at (4,4) with 1500 movement points
    And a learning stone on (5,4)
    When the bot plays player 2's turn
    Then "Bolt" is on 1000 XP

  Scenario: A stone this seat has drunk from is no longer a target
    Given player 1's town stands at (30,30)
    And hero "Bolt" of player 2 at (4,4) with 100 movement points
    And a learning stone on (5,4)
    And player 2 has drunk from the stone at (5,4)
    When the bot plays player 2's turn
    Then "Bolt" is on 0 XP

  Scenario: A dwelling is a fight the bot will take
    Given hero "Bolt" of player 2 at (4,4) with 1500 movement points
    And a dwelling of wolves on (5,4) with 1 raiders guarding it
    When the bot plays player 2's turn
    Then an encounter is pending at (5,4)
