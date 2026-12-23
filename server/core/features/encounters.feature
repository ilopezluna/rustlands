Feature: Encounters on the adventure map (M2 wiring)
  Scenario: Walking into a neutral stack opens a battle, paying only for the approach
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with 10 riflemen
    And a neutral stack of 5 raiders on (3,0)
    When "Ash" moves onto (3,0)
    Then an encounter is pending at (3,0)
    And "Ash" is still at (2,0)
    And "Ash" has 1360 movement points left

  Scenario: Walking into an enemy hero in the open opens a battle
    Given a 36x36 square-tile map
    And hero "Ash" at (13,15) with 1000 movement points
    And hero "Bolt" at (14,15) with 1000 movement points
    When "Ash" moves onto (14,15)
    Then an encounter is pending at (14,15)
    And the encounter kind is enemy hero
