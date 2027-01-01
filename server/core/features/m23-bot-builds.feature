Feature: The bot builds its town (M23-T1)
  The bot climbs one rung of the town ladder per turn, in a fixed order, and
  lets `Match::build` decide what is legal and what it can pay for. The queue
  settles when the bot hands its turn over, so the scenario reads the town, not
  the queue.

  Background:
    Given a 36x36 square-tile map
    And it is player 2's turn

  Scenario: A bot with scrap raises the barracks first
    Given player 2 has 2000 scrap and 2000 cells and 2000 components
    When the bot plays player 2's turn
    Then player 2's town lists "village_hall, barracks"

  Scenario: The ladder skips what is already built
    Given player 2 has 2000 scrap and 2000 cells and 2000 components
    And player 2 has built the barracks
    When the bot plays player 2's turn
    Then player 2's town lists "village_hall, barracks, archery_range"

  Scenario: A broke bot builds nothing
    Given player 2 has 10 scrap and 10 cells
    When the bot plays player 2's turn
    Then player 2's town lists "village_hall"

  Scenario: The bot raises one rung a turn, not two
    Given player 2 has 5000 scrap and 5000 cells and 5000 components
    When the bot plays player 2's turn
    Then player 2's town lists "village_hall, barracks"
