Feature: A hero's spell points follow its knowledge
  M17-T1: the mana cap is 10 points per point of knowledge (HoMM3's knowledge
  stat), and it replaces the level-driven cap of M12. The day rollover refills
  to that cap; nothing else moves the ceiling.

  Scenario: Knowledge sets the spell-point cap
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 stands on 3 knowledge
    Then "Ash" has a spell-point cap of 30

  Scenario: The rollover refills to the knowledge cap
    Given a 36x36 square-tile map
    Given hero "Ash" of player 1 stands on 2 knowledge
    Given hero "Ash" of player 1 has spent all its mana
    When the day rolls over 1 times
    Then "Ash" stands on 20 mana

  Scenario: A hero at one knowledge keeps the old cap
    Given a 36x36 square-tile map
    Then "Ash" has a spell-point cap of 10
