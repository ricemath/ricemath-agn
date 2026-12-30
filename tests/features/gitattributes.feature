Feature: Git attributes
  Git checks out text files with LF line ends on all platforms.

  Scenario: Text files use LF and binary types are marked
    Given the file .gitattributes
    When it is read
    Then it has the line "* text=auto eol=lf"
    And it has a binary rule for each binary file type

  Scenario: A text file checks out with LF line ends
    Given the file .gitattributes and the tracked file Cargo.toml
    When git check-attr text eol runs on that file
    Then it reports text auto and eol lf
