Feature: Encounters on the adventure map (M2 wiring)
  Scenario: Walking into a neutral stack opens a battle, spending no movement points
    Given a 16x16 square-tile map
    And hero "Ash" of player 1 with 10 riflemen
    And a neutral stack of 5 raiders on (1,0)
    When "Ash" moves onto (1,0)
    Then an encounter is pending at (1,0)
    And "Ash" is still at (0,0)
    And "Ash" has 10 movement points left

  Scenario: Walking into an enemy hero opens a battle
    Given a 16x16 square-tile map
    And hero "Ash" at (14,15) with 10 movement points
    When "Ash" moves onto (15,15)
    Then an encounter is pending at (15,15)
