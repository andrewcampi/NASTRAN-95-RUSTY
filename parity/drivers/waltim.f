      PROGRAM WALTDR
C     Auto-generated bit-exact parity driver for WALTIM (Rusty Etch).
      INTEGER A_WALSEC
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_WALSEC = 2
      CALL WALTIM(A_WALSEC)
      WRITE (6, 900) 1
      WRITE (6, 908) 'WALSEC', 1, A_WALSEC
C     ---- CASE 2 ----
      A_WALSEC = 0
      CALL WALTIM(A_WALSEC)
      WRITE (6, 900) 2
      WRITE (6, 908) 'WALSEC', 1, A_WALSEC
C     ---- CASE 3 ----
      A_WALSEC = -1
      CALL WALTIM(A_WALSEC)
      WRITE (6, 900) 3
      WRITE (6, 908) 'WALSEC', 1, A_WALSEC
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
