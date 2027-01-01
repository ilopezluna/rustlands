Feature: The AI upgrades too (M21-T3)
  The bot spends what the recruit step leaves on the forge, and the wilds carry
  the upgraded kinds so the far half of the map is a real threat.

  Background:
    Given a 36x36 square-tile map
    And it is player 2's turn

  # M24-T3: the bot is the Swarm seat, so its upgrade is the marauder.
  Scenario: The bot spends its scrap on the upgrades it can afford
    Given player 2 has 4000 scrap and 4000 cells and 4000 components
    And player 2 has built the barracks
    And player 2 has built the forge
    When the bot plays player 2's turn
    Then the army of "Bolt" holds a marauders stack
    And player 2 does not hold 4000 scrap

  Scenario: A bot with no forge keeps its base kind
    Given player 2 has 4000 scrap and 4000 cells and 4000 components
    And player 2 has built the barracks
    When the bot plays player 2's turn
    Then the army of "Bolt" does not hold a marauders stack

  Scenario: The wilds carry upgraded kinds
    When the standard seed is placed
    Then the seeded neutrals include dire wolves and revenants
