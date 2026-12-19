Feature: Encounters on the adventure map (M2 wiring)
  Scenario: Walking into a neutral stack opens a battle, paying only for the approach
    Given a 16x16 square-tile map
    And hero "Ash" of player 1 with 10 riflemen
    And a neutral stack of 5 raiders on (3,0)
    When "Ash" moves onto (3,0)
    Then an encounter is pending at (3,0)
    And "Ash" is still at (2,0)
    And "Ash" has 8 movement points left

  Scenario: Walking into an enemy hero opens a battle
    Given a 16x16 square-tile map
    And hero "Ash" at (14,15) with 10 movement points
    When "Ash" moves onto (15,15)
    Then an encounter is pending at (15,15)
    And the encounter kind is enemy hero
