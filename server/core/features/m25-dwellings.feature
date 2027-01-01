Feature: The wilds sell creatures (M25-T2)
  A neutral dwelling holds its guards until someone takes it; from then on it
  feeds that seat a week at a time, and the hero standing on it can buy.

  Scenario: A guarded dwelling must be taken
    Given a 36x36 square-tile map
    And a dwelling of wolves on (3,3) with 3 raiders guarding it
    And hero "Ash" of player 1 at (3,2) with 1500 movement points
    When "Ash" moves to (3,3)
    Then an encounter is pending at (3,3)

  Scenario: A taken dwelling can be bought from
    Given a 36x36 square-tile map
    And a dwelling of wolves on (3,3) flagged to player 1 with 7 wolves in stock
    And hero "Ash" of player 1 at (3,3) with 1500 movement points
    And player 1 has 500 scrap and 500 cells
    When player 1 recruits 2 wolves at (3,3)
    Then the army of "Ash" holds a wolves stack
    And the dwelling at (3,3) holds 5 wolves

  Scenario: A dwelling that is not yours is refused
    Given a 36x36 square-tile map
    And a dwelling of wolves on (3,3) flagged to player 2 with 7 wolves in stock
    And hero "Ash" of player 1 at (3,3) with 1500 movement points
    When player 1 tries to recruit 1 wolves at (3,3)
    Then the recruit is rejected with NotFlagged

  Scenario: The week refills a taken dwelling
    Given a 36x36 square-tile map
    And a dwelling of wolves on (3,3) flagged to player 1 with 2 wolves in stock
    When the day rolls over 7 times
    Then the dwelling at (3,3) holds 9 wolves
