Feature: The bot trades its surplus (M26-T3)
  A bot with a market converts what it cannot spend into what it needs; without
  one it hoards and stops building.

  Background:
    Given a 36x36 square-tile map
    And it is player 2's turn

  Scenario: A rich bot converts what it cannot spend
    Given player 2 has built the marketplace
    And player 2 has 2000 scrap and 0 cells and 2000 components
    When the bot plays player 2's turn
    Then player 2 has fewer scrap than 2000
    And player 2 has more cells than 0

  Scenario: A bot without a market keeps its stock
    Given player 2 has 2000 scrap and 0 cells and 2000 components
    When the bot plays player 2's turn
    Then player 2 has 2000 scrap exactly
