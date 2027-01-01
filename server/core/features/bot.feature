Feature: A rule-based bot drives the adventure map
  Background:
    Given a 36x36 square-tile map
    And it is player 2's turn
    # M16-T3: the bot sieges an undefended town as its last resort, so the
    # human's town sits far away unless a scenario brings it close on purpose.
    And player 1's town stands at (30,30)

  Scenario: The bot grabs the nearest pickup first
    Given hero "Bolt" of player 2 at (0,1) with 100 movement points
    And an scrap pile of 3 on (0,2)
    And a cells pile of 5 on (4,1)
    When the bot plays player 2's turn
    Then "Bolt" is at (0,2)
    And a cells pile of 5 stands on (4,1)
    And player 1 becomes the current player again

  Scenario: The bot chains pickups within its reach
    Given hero "Bolt" of player 2 at (0,1) with 1000 movement points
    And an scrap pile of 3 on (0,2)
    And a cells pile of 5 on (0,3)
    When the bot plays player 2's turn
    Then both piles are gone
    And "Bolt" is at (0,3)
    And player 1 becomes the current player again

  Scenario: The bot engages a winnable neutral stack
    Given hero "Bolt" of player 2 at (0,1) with 1000 movement points
    And a neutral stack of 2 raiders on (0,3)
    When the bot plays player 2's turn
    Then an encounter is pending at (0,3)
    And player 1 becomes the current player again

  Scenario: The bot refuses an unwinnable neutral stack
    Given hero "Bolt" of player 2 at (0,1) with 1000 movement points
    And a neutral stack of 999 raiders on (0,3)
    When the bot plays player 2's turn
    Then "Bolt" is at (0,1)
    And the raiders still stand on (0,3)
    And player 1 becomes the current player again

  Scenario: The bot recruits at its own town when it stands there
    Given player 2 has built the barracks
    And player 2 has 500 scrap and 60 cells
    When the bot plays player 2's turn
    # M23-T2: the army already holds a rifleman, so the thin rung is the raider.
    Then player 2's town garrison holds "1 raiders"
    And player 1 becomes the current player again

  Scenario: Nothing happens and the bot ends its turn
    When the bot plays player 2's turn
    Then "Bolt" is at (15,15)
    And player 1 becomes the current player again

  Scenario: The bot never acts outside its own turn
    Given it is player 1's turn
    When the bot plays player 2's turn
    Then "Bolt" is at (15,15)
    And player 1 becomes the current player again

  Scenario: The bot takes an undefended town next door
    Given player 1's town stands at (14,15)
    And hero "Bolt" at (13,15) with 1000 movement points
    When the bot plays player 2's turn
    Then a town capture is reported
    And the town at (14,15) belongs to player 2

  Scenario: The bot leaves a garrison it cannot beat alone
    Given player 1's town stands at (14,15)
    And player 1's town garrison holds 40 raiders
    And hero "Bolt" at (13,15) with 1000 movement points
    When the bot plays player 2's turn
    Then the town at (14,15) belongs to player 1
    And "Bolt" is at (13,15)
