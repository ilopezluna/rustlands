Feature: Every creature does something (M22-T3)
  The forge's six kinds are not just bigger numbers: each one does a thing the
  base kind cannot. The base six stay plain — that is what the upgrade buys.

  Scenario: The table is one entry per upgraded kind
    Given a 36x36 square-tile map
    Then veterans fight with first strike
    And marksmen fight with pierce
    And marauders fight with pillage
    And stalkers fight with evade
    And dire wolves fight with double strike
    And revenants fight with drain
    And riflemen have no ability

  Scenario: A dire wolf strikes twice
    Given a battle with attacker stacks "2 dire wolves" and defender stacks "10 riflemen"
    When the wolves strike the riflemen
    Then the riflemen lost more than one wolf's blow

  Scenario: A revenant drinks what it deals
    Given a battle with attacker stacks "6 revenants" and defender stacks "2 riflemen"
    When the riflemen wound the revenants and the revenants strike back
    Then the revenants stand above their wounded pool

  Scenario: A stalker slips the first blow of the round
    Given a battle with attacker stacks "1 stalkers" and defender stacks "10 raiders"
    When the raiders strike the stalker once
    Then the stalker took no damage

  Scenario: The marksman's shot goes through the shields
    Given a battle with attacker stacks "6 marksmen" and defender stacks "10 raiders"
    When the raiders stand on the defensive and the marksmen shoot them
    Then the shot landed as if the raiders were bare

  Scenario: The first strike wins its speed band
    Given a battle with attacker stacks "6 archers; 6 veterans" and defender stacks "10 raiders"
    Then the acting order of round 1 is "6 veterans, 10 raiders, 6 archers"
