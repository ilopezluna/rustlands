Feature: Heroes carry armies of multiple unit kinds
  Scenario: The acting order interleaves kinds by speed, ties favor the attacker
    Given a battle with attacker stacks "10 riflemen; 5 archers" and defender stacks "4 raiders"
    Then the acting order is "10 riflemen, 4 raiders, 5 archers"

  Scenario: Casualties return per kind after a quick resolve
    Given a battle with attacker stacks "3 riflemen; 6 archers" and defender stacks "12 raiders"
    When the battle is quick-resolved
    Then the attacker's survivors are "4 archers"
