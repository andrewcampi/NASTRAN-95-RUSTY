      PROGRAM ENCODR
C     Auto-generated bit-exact parity driver for ENCODE (Rusty Etch).
      INTEGER A_II
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_II = 3
      CALL ENCODE(A_II)
      WRITE (6, 900) 1
      WRITE (6, 908) 'II', 1, A_II
C     ---- CASE 2 ----
      A_II = 0
      CALL ENCODE(A_II)
      WRITE (6, 900) 2
      WRITE (6, 908) 'II', 1, A_II
C     ---- CASE 3 ----
      A_II = -4
      CALL ENCODE(A_II)
      WRITE (6, 900) 3
      WRITE (6, 908) 'II', 1, A_II
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
