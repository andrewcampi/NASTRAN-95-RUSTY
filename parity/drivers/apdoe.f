      PROGRAM APDODR
C     Auto-generated bit-exact parity driver for APDOE (Rusty Etch).
      INTEGER A_ID
      INTEGER A_Z(2048)
      INTEGER A_START
      INTEGER A_END
      INTEGER A_FOUND
      INTEGER A_COUNT
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_ID = 5
      DO 101 IDX_K = 1, 2048
         A_Z(IDX_K) = 0
  101 CONTINUE
      A_Z(1) = 19
      A_Z(2) = -9
      A_Z(3) = 7
      A_Z(4) = 0
      A_Z(5) = -8
      A_Z(6) = -4
      A_Z(7) = 9
      A_Z(8) = 8
      A_Z(9) = -6
      A_Z(10) = -7
      A_Z(11) = 5
      A_Z(12) = 3
      A_Z(13) = 14
      A_Z(14) = 1
      A_Z(15) = 11
      A_Z(16) = -1
      A_Z(17) = 1
      A_Z(18) = -2
      A_Z(19) = 10
      A_Z(20) = 13
      A_Z(21) = 12
      A_Z(22) = 9
      A_Z(23) = 18
      A_Z(24) = 18
      A_Z(25) = 16
      A_Z(26) = 10
      A_Z(27) = 17
      A_Z(28) = 10
      A_Z(29) = -4
      A_Z(30) = -7
      A_Z(31) = 6
      A_Z(32) = 17
      A_START = 2
      A_END = 2
      A_FOUND = 1
      A_COUNT = 4
      CALL APDOE(A_ID, A_Z, A_START, A_END, A_FOUND, A_COUNT)
      WRITE (6, 900) 1
      WRITE (6, 908) 'FOUND', 1, A_FOUND
      WRITE (6, 908) 'COUNT', 1, A_COUNT
C     ---- CASE 2 ----
      A_ID = 1
      DO 102 IDX_K = 1, 2048
         A_Z(IDX_K) = 0
  102 CONTINUE
      A_Z(1) = -5
      A_Z(2) = 14
      A_Z(3) = 13
      A_Z(4) = -7
      A_Z(5) = 13
      A_Z(6) = 8
      A_Z(7) = -1
      A_Z(8) = 4
      A_Z(9) = -1
      A_Z(10) = 2
      A_Z(11) = -5
      A_Z(12) = -3
      A_Z(13) = 16
      A_Z(14) = 1
      A_Z(15) = 15
      A_Z(16) = 18
      A_Z(17) = 1
      A_Z(18) = 7
      A_Z(19) = 5
      A_Z(20) = 19
      A_Z(21) = -10
      A_Z(22) = 7
      A_Z(23) = 7
      A_Z(24) = -6
      A_Z(25) = 12
      A_Z(26) = 17
      A_Z(27) = 8
      A_Z(28) = 11
      A_Z(29) = -7
      A_Z(30) = 1
      A_Z(31) = 18
      A_Z(32) = 9
      A_START = 1
      A_END = 1
      A_FOUND = 1
      A_COUNT = 1
      CALL APDOE(A_ID, A_Z, A_START, A_END, A_FOUND, A_COUNT)
      WRITE (6, 900) 2
      WRITE (6, 908) 'FOUND', 1, A_FOUND
      WRITE (6, 908) 'COUNT', 1, A_COUNT
C     ---- CASE 3 ----
      A_ID = 4
      DO 103 IDX_K = 1, 2048
         A_Z(IDX_K) = 0
  103 CONTINUE
      A_Z(1) = 17
      A_Z(2) = 7
      A_Z(3) = 13
      A_Z(4) = 19
      A_Z(5) = -6
      A_Z(6) = 0
      A_Z(7) = 0
      A_Z(8) = 13
      A_Z(9) = 20
      A_Z(10) = -4
      A_Z(11) = 3
      A_Z(12) = 14
      A_Z(13) = -8
      A_Z(14) = 11
      A_Z(15) = 8
      A_Z(16) = 7
      A_Z(17) = -9
      A_Z(18) = 19
      A_Z(19) = 17
      A_Z(20) = -6
      A_Z(21) = 4
      A_Z(22) = 7
      A_Z(23) = 15
      A_Z(24) = 19
      A_Z(25) = -8
      A_Z(26) = -1
      A_Z(27) = 9
      A_Z(28) = 7
      A_Z(29) = 6
      A_Z(30) = -7
      A_Z(31) = 0
      A_Z(32) = -7
      A_START = 4
      A_END = 3
      A_FOUND = 5
      A_COUNT = 4
      CALL APDOE(A_ID, A_Z, A_START, A_END, A_FOUND, A_COUNT)
      WRITE (6, 900) 3
      WRITE (6, 908) 'FOUND', 1, A_FOUND
      WRITE (6, 908) 'COUNT', 1, A_COUNT
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
