Feature: The bot recruits a mix (M23-T2)
  The bot buys what its ARMY is thinnest in, not the cheapest rung: a hero with
  a column of riflemen buys archers, and a fresh hero buys up the ladder.

  Background:
    Given a 36x36 square-tile map
    And it is player 2's turn

  # M24-T1: player 2 is the Swarm seat, so its second rung is the scavenger.
  Scenario: A bot holding raiders buys the next rung
    Given player 2 has 2000 scrap and 2000 cells and 2000 components
    And player 2's town already has the buildings "village_hall, barracks, kennel"
    And the town of player 2 has 5 scavengers available
    When the bot plays player 2's turn
    Then player 2's town garrison holds a scavengers stack

  Scenario: The bot does not pile onto its biggest stack
    Given player 2 has 2000 scrap and 2000 cells and 2000 components
    And player 2 has built the barracks
    When the bot plays player 2's turn
    Then player 2's town garrison does not hold a riflemen stack

  Scenario: The richest stock still buys only one rung a turn
    Given player 2 has 5000 scrap and 5000 cells and 5000 components
    And player 2 has built the barracks
    And player 2 has built the archery_range
    When the bot plays player 2's turn
    Then player 2's town garrison holds one stack
