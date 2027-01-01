Feature: The bot comes home to defend (M23-T3)
  A wall is worth nothing without the army behind it: when an enemy hero closes
  on the bot's town, the bot walks home before it chases anything else.

  Background:
    Given a 36x36 square-tile map
    And it is player 2's turn

  Scenario: A threat pulls the bot home
    Given hero "Bolt" of player 2 at (10,15) with 1500 movement points
    And hero "Ash" of player 1 at (12,15) with 100 movement points
    When the bot plays player 2's turn
    Then "Bolt" is at (15,15)

  Scenario: No threat, so the pile wins
    Given hero "Bolt" of player 2 at (10,15) with 1500 movement points
    And hero "Ash" of player 1 at (34,34) with 100 movement points
    And an scrap pile of 3 on (9,15)
    When the bot plays player 2's turn
    Then "Bolt" is at (9,15)

  Scenario: Home with a threat, the hero stays and the town spends
    Given hero "Bolt" of player 2 at (15,15) with 1500 movement points
    And hero "Ash" of player 1 at (17,15) with 100 movement points
    And an scrap pile of 3 on (14,15)
    When the bot plays player 2's turn
    Then "Bolt" is at (15,15)
