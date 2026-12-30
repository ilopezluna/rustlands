Feature: Three artefacts, three levers (M18-T2)
  An artefact is not a new system: it is another term inside the SAME helpers
  M17 built, so a hero's numbers can never disagree with the map's own pricing.
  The boots buy movement inside daily_allowance, the blade's points ride
  battle_stats (the one place a battle reads a hero's side), and the cell's
  headroom lives in Hero::mana_max, which every cap read goes through.

  Scenario: The boots buy a longer day
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 with 20 riflemen
    Given hero "Ash" of player 1 carries "swift boots"
    When both players end their turns
    Then "Ash" has 1860 movement points left

  Scenario: The boots stack on top of logistics
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 with 20 riflemen
    Given hero "Ash" of player 1 has logistics rank 1
    Given hero "Ash" of player 1 carries "swift boots"
    When both players end their turns
    # 1560 + 156 (logistics) + 300 (boots), the flat points AFTER the percentage.
    Then "Ash" has 2016 movement points left

  Scenario: The blade stiffens the hero's side of a battle
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 carries "oiled blade"
    Then "Ash"'s battle stats read 1 attack, 1 defense and 1 power

  Scenario: The cell raises the spell-point cap and the day's refill
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 stands on 1 knowledge
    Given hero "Ash" of player 1 carries "charged cell"
    Then "Ash" has a spell-point cap of 14
    When both players end their turns
    Then "Ash" stands on 14 mana

  Scenario: A duplicate takes a slot and counts once
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 with 20 riflemen
    Given hero "Ash" of player 1 carries "swift boots"
    Given hero "Ash" of player 1 carries "swift boots"
    Then "Ash" carries 2 artefacts
    And "Ash"'s daily allowance is 1860

  Scenario: An empty bag leaves the levers alone
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 with 20 riflemen
    Then "Ash"'s daily allowance is 1560
    And "Ash"'s battle stats read 0 attack, 0 defense and 1 power
    And "Ash" has a spell-point cap of 10
