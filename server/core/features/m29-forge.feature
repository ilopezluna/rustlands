Feature: The forge knows the new rungs (M29-T3)
  The forge turns every rung, including the two the deeper ladder added, and the
  four new halves each do something the base kind cannot.

  Scenario: The upper pairs turn
    Given a 36x36 square-tile map
    Then the upgrade of sentinels is praetorians and it is stronger
    And the upgrade of hive lords is brood queens and it is stronger

  Scenario: The forge prices the new rungs higher
    Given a 36x36 square-tile map
    Then upgrading sentinels costs 200 each
    And upgrading wardens costs 400 each

  Scenario: The four new halves have abilities
    Given a 36x36 square-tile map
    Then praetorians fight with steadfast
    And castellans fight with aegis
    And berserkers fight with frenzy
    And brood queens fight with spawn
