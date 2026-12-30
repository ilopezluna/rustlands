Feature: The mage guild teaches the book (M19-T3)
  A town's mage guild is the ceiling on what a visiting hero can learn: its
  level picks the spells, and only a hero standing in its own town studies it.

  Scenario: A town without a guild teaches nothing
    Given a 36x36 square-tile map
    When player 1's hero visits its own town
    Then player 1's hero knows 2 spells

  Scenario: A first-level guild teaches every level-1 spell the hero lacks
    Given a 36x36 square-tile map
    And player 1 has built the mage_guild
    Then player 1's hero knows the spells "static_burst, overcharge, spark, stone_skin, mend, far_sight"
    And player 1's hero does not know tempest

  Scenario: The guild's level caps what can be learned
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells and 5000 components
    And player 1 has built the mage_guild
    And player 1 has built the mage_guild_2
    Then player 1's hero knows 11 spells
    And player 1's hero does not know stormfront

  Scenario: A third-level guild teaches all fourteen
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells and 5000 components
    And player 1 has built the mage_guild
    And player 1 has built the mage_guild_2
    And player 1 has built the mage_guild_3
    Then player 1's hero knows 16 spells

  Scenario: The guild teaches only a hero that comes home
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 at (5,5) with 1500 movement points
    And player 1 has built the mage_guild
    Then player 1's hero knows 2 spells
    When player 1's hero visits its own town
    Then player 1's hero knows 6 spells

  Scenario: The guild chain needs its prerequisite
    Given a 36x36 square-tile map
    When player 1 tries to build the mage_guild_3
    Then the build is rejected with MissingPrerequisite
