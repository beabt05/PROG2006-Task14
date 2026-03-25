import System.IO
import Data.List (maximumBy)
import Data.Ord (comparing)

parseLine :: String -> (String, String, Int)
parseLine line =
    let ws = words line
        firstName = ws !! 0
        lastName  = ws !! 1
        count     = read (ws !! 2) :: Int
    in (firstName, lastName, count)

main :: IO ()
main = do
    contents <- getContents
    let ls = filter (not . null) (lines contents)
    let entries = map parseLine ls
    let counts = map (\(_,_,c) -> c) entries
    let maxEggs = maximum counts
    let totalExtra = sum (map (\c -> maxEggs - c) counts)
    putStrLn $ "Max eggs found: " ++ show maxEggs
    putStrLn $ "Extra eggs needed: " ++ show totalExtra
