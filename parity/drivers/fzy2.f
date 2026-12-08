      PROGRAM FZY2DR
C     Auto-generated bit-exact parity driver for FZY2 (Rusty Etch).
      REAL A_XIJ
      REAL A_X1
      REAL A_X2
      REAL A_ETA
      REAL A_ZETA
      REAL A_YB
      REAL A_ZB
      REAL A_A
      REAL A_BETA2
      REAL A_CBAR
      REAL A_K
      REAL A_FZZR
      REAL A_FZZI
      REAL A_FZYR
      REAL A_FZYI
      REAL A_FYZR
      REAL A_FYZI
      REAL A_FYYR
      REAL A_FYYI
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_XIJ = 2.750000E0
      A_X1 = 2.750000E0
      A_X2 = -1.250000E0
      A_ETA = 2.250000E0
      A_ZETA = 2.250000E0
      A_YB = 3.250000E0
      A_ZB = -1.500000E0
      A_A = -2.250000E0
      A_BETA2 = -0.500000E0
      A_CBAR = 0.750000E0
      A_K = -2.250000E0
      A_FZZR = -1.000000E0
      A_FZZI = -2.750000E0
      A_FZYR = -2.500000E0
      A_FZYI = 3.000000E0
      A_FYZR = 3.000000E0
      A_FYZI = 1.000000E0
      A_FYYR = 3.750000E0
      A_FYYI = 3.250000E0
      CALL FZY2(A_XIJ, A_X1, A_X2, A_ETA, A_ZETA, A_YB, A_ZB, A_A, A_BETA2, A_CBAR, A_K, A_FZZR, A_FZZI, A_FZYR, A_FZYI, A_FYZR, A_FYZI, A_FYYR, A_FYYI)
      WRITE (6, 900) 1
      WRITE (6, 908) 'FZZR', 1, A_FZZR
      WRITE (6, 908) 'FZZI', 1, A_FZZI
      WRITE (6, 908) 'FZYR', 1, A_FZYR
      WRITE (6, 908) 'FZYI', 1, A_FZYI
      WRITE (6, 908) 'FYZR', 1, A_FYZR
      WRITE (6, 908) 'FYZI', 1, A_FYZI
      WRITE (6, 908) 'FYYR', 1, A_FYYR
      WRITE (6, 908) 'FYYI', 1, A_FYYI
C     ---- CASE 2 ----
      A_XIJ = 1.250000E0
      A_X1 = 2.000000E0
      A_X2 = -1.000000E0
      A_ETA = -2.000000E0
      A_ZETA = -3.250000E0
      A_YB = 3.500000E0
      A_ZB = -3.000000E0
      A_A = 1.750000E0
      A_BETA2 = 1.750000E0
      A_CBAR = -2.750000E0
      A_K = 3.000000E0
      A_FZZR = -1.000000E0
      A_FZZI = -3.750000E0
      A_FZYR = -0.500000E0
      A_FZYI = 3.500000E0
      A_FYZR = -1.750000E0
      A_FYZI = 3.750000E0
      A_FYYR = -2.000000E0
      A_FYYI = 2.000000E0
      CALL FZY2(A_XIJ, A_X1, A_X2, A_ETA, A_ZETA, A_YB, A_ZB, A_A, A_BETA2, A_CBAR, A_K, A_FZZR, A_FZZI, A_FZYR, A_FZYI, A_FYZR, A_FYZI, A_FYYR, A_FYYI)
      WRITE (6, 900) 2
      WRITE (6, 908) 'FZZR', 1, A_FZZR
      WRITE (6, 908) 'FZZI', 1, A_FZZI
      WRITE (6, 908) 'FZYR', 1, A_FZYR
      WRITE (6, 908) 'FZYI', 1, A_FZYI
      WRITE (6, 908) 'FYZR', 1, A_FYZR
      WRITE (6, 908) 'FYZI', 1, A_FYZI
      WRITE (6, 908) 'FYYR', 1, A_FYYR
      WRITE (6, 908) 'FYYI', 1, A_FYYI
C     ---- CASE 3 ----
      A_XIJ = 2.750000E0
      A_X1 = 2.500000E0
      A_X2 = -2.500000E0
      A_ETA = 2.750000E0
      A_ZETA = 1.250000E0
      A_YB = -2.000000E0
      A_ZB = -1.500000E0
      A_A = 0.750000E0
      A_BETA2 = 1.000000E0
      A_CBAR = -3.000000E0
      A_K = 0.750000E0
      A_FZZR = 1.750000E0
      A_FZZI = -1.750000E0
      A_FZYR = -3.250000E0
      A_FZYI = -2.250000E0
      A_FYZR = -2.000000E0
      A_FYZI = 1.250000E0
      A_FYYR = -1.750000E0
      A_FYYI = -3.250000E0
      CALL FZY2(A_XIJ, A_X1, A_X2, A_ETA, A_ZETA, A_YB, A_ZB, A_A, A_BETA2, A_CBAR, A_K, A_FZZR, A_FZZI, A_FZYR, A_FZYI, A_FYZR, A_FYZI, A_FYYR, A_FYYI)
      WRITE (6, 900) 3
      WRITE (6, 908) 'FZZR', 1, A_FZZR
      WRITE (6, 908) 'FZZI', 1, A_FZZI
      WRITE (6, 908) 'FZYR', 1, A_FZYR
      WRITE (6, 908) 'FZYI', 1, A_FZYI
      WRITE (6, 908) 'FYZR', 1, A_FYZR
      WRITE (6, 908) 'FYZI', 1, A_FYZI
      WRITE (6, 908) 'FYYR', 1, A_FYYR
      WRITE (6, 908) 'FYYI', 1, A_FYYI
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
